//! Face-down spells and permanents (rule 708; 708.1: some cards allow
//! them), which morph and megamorph (702.37), disguise (702.168), manifest
//! (701.40), manifest dread (701.62) and cloak (701.58) make.
//!
//! How it's built:
//! - The object keeps its card (`GameObject::card`); `face_down` says it's
//!   face down and `face_down_as` ([`FaceDown`]) which ability or rule made
//!   it so (708.6: its controller must know it). A card exiled face down
//!   (406.3) has `face_down` alone.
//! - 708.2 / 708.2a / 613.2b: in layer 1b the layer system replaces its
//!   copiable values with the face-down characteristics ([`characteristics`]:
//!   a 2/2 creature with no text, name, subtypes or mana cost, and ward {2}
//!   for disguise, 702.168b, and cloak, 701.58a), wherever it is; everything
//!   else (types, abilities, P/T effects) applies on top. 707.2: a copy of it
//!   copies those ([`GameObject::copiable_values`]); 708.10: a face-down
//!   permanent that becomes a copy of something keeps them while face down
//!   (the copy effect is in layer 1a, under 1b).
//! - 708.3 / 708.4: it's turned face down before it's put onto the
//!   battlefield or the stack (`face_down_as` is set on the card first,
//!   and moving it carries it along), so its own "enters" abilities and "as
//!   this enters" replacements don't apply and what cares about the spell's
//!   characteristics sees the face-down ones.
//! - 708.5: only its controller may look at it (`GameState::visible_to`);
//!   708.9: it's revealed as it leaves the battlefield or, other than by
//!   resolving, the stack ([`left_face_down`]), and when the game ends.
//! - 708.7 / 116.2b: turning it face up is a special action
//!   (`GameAction::TurnFaceUp`, [`turn_face_up`]) any time its controller
//!   has priority: paying its morph (702.37e) or disguise (702.168d) cost,
//!   or, for a manifested or cloaked creature card, its mana cost (701.40b,
//!   701.58b). 708.8: its copiable values revert, effects on it keep
//!   applying, and it doesn't "enter" again; `GameEvent::TurnedFaceUp`
//!   ("when this is turned face up", [`Trigger::turned_face_up`]).
//! - Casting face down (708.4) is an alternative cost ({3},
//!   `AlternativeCost::Morph` / `Disguise`), through the extension point
//!   `mechanics::alternative_cost`; [`begin_casting`] turns the card face
//!   down as the casting is proposed (like an Adventure, 716.3a).
//! - 708.8: an effect may turn a face-down permanent face up without any
//!   cost (`Effect::TurnFaceUp`, [`turn_face_up_by_effect`]); 708.7 / 101.2:
//!   "it can't be turned face up" (`Restriction::CantBeTurnedFaceUp`) stops
//!   both that and the special action.
//! - 708.5: an effect may let a player look at face-down permanents they
//!   don't control (`StaticAbility::MayLookAt`, read by
//!   `GameState::visible_to`).
//! - 708.12: an instruction that needs information about a revealed
//!   face-down permanent uses its card's characteristics, ignoring
//!   continuous effects (`Predicate::TypeFaceUp`: "if it's a creature
//!   card").

use crate::ability::{Ability, Trigger};
use crate::action::{AlternativeCost, Payment};
use crate::card::{CardDefinition, CardType};
use crate::engine::asker::Asker;
use crate::engine::casting::{self, PaymentPurpose};
use crate::engine::costs::{CostFor, CostPayer};
use crate::engine::triggers;
use crate::error::InvalidAction;
use crate::event::{EventFilter, EventKind, GameEvent};
use crate::i18n::{Arg, msg};
use crate::ids::{ObjectId, PlayerId};
use crate::mana::ManaCost;
use crate::object::GameObject;
use crate::state::GameState;
use crate::subtypes::CreatureType;
use crate::target::ObjectFilter;
use crate::zone::Zone;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Which ability or rule made a spell or permanent face down (rules 708.2,
/// 708.6), which decides its face-down characteristics and how it may be
/// turned face up.
#[derive(
    Copy,
    Clone,
    Debug,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub enum FaceDown {
    /// Cast face down with morph or megamorph (rule 702.37c): a 2/2
    /// creature; turned face up for its morph cost (702.37e).
    Morph,
    /// Cast face down with disguise (rule 702.168b): a 2/2 creature with
    /// ward {2}; turned face up for its disguise cost (702.168d).
    Disguise,
    /// Manifested (rule 701.40a; manifest dread, 701.62a): a 2/2 creature;
    /// a creature card is turned face up for its mana cost (701.40b), a card
    /// with morph or disguise for that cost too (701.40c-d).
    Manifest,
    /// Cloaked (rule 701.58a): a 2/2 creature with ward {2}; turned face up
    /// like a manifested permanent (701.58b-d).
    Cloak,
    /// Cast face down by an effect (`Effect::cast_face_down`): a 2/2
    /// creature; if it would assign or deal damage, be dealt damage or
    /// become tapped, it's turned face up first ([`turn_up_first`]).
    /// Otherwise only a morph or disguise cost of its own turns it face up.
    UntilItActs,
    /// Put onto the battlefield or turned face down by an effect that lists
    /// its characteristics (rule 708.2: "they're 5/5 artifact creatures",
    /// "they're 2/2 Horror creatures"): a `power`/`toughness` creature, an
    /// artifact too with `artifact`, of this creature type, with no text,
    /// name, other subtypes or mana cost (708.2a). Nothing but a morph or
    /// disguise ability of its own turns it face up.
    Stated {
        power: i32,
        toughness: i32,
        artifact: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        subtype: Option<CreatureType>,
    },
    /// Put onto the battlefield face down by an effect that makes it a land
    /// (rules 708.2, 708.2a: "It's a Forest land. (It has no other types or
    /// abilities.)"): a land with this basic land type, whose mana ability
    /// is the only one it has (305.6), and no other characteristics. Never
    /// a creature: it enters as this land (708.3). Turned face up like a
    /// `Stated` one.
    Land {
        land_type: crate::subtypes::BasicLandType,
    },
    /// An instant or sorcery card put onto the battlefield face down by an
    /// effect that notes its name (rule 708.2): a creature with "Whenever
    /// this creature deals combat damage to a player, you may create a copy
    /// of the card with the noted name. You may cast the copy without paying
    /// its mana cost" and "If this creature would leave the battlefield,
    /// exile it instead of putting it anywhere else". The name noted
    /// (`GameObject::noted_card`) isn't one of its characteristics. Never
    /// turned face up (708.2).
    NotedSpell { power: i32, toughness: i32 },
}

impl FaceDown {
    /// "They're [power]/[toughness] [creature type] creatures" (rule 708.2).
    pub fn stated(power: i32, toughness: i32, subtype: Option<&str>) -> FaceDown {
        FaceDown::Stated {
            power,
            toughness,
            artifact: false,
            subtype: subtype.map(CreatureType::named),
        }
    }

    /// "They're [power]/[toughness] [creature type] artifact creatures" (rule
    /// 708.2).
    pub fn stated_artifact(power: i32, toughness: i32, subtype: Option<&str>) -> FaceDown {
        FaceDown::Stated {
            power,
            toughness,
            artifact: true,
            subtype: subtype.map(CreatureType::named),
        }
    }

    /// Rules 702.168b / 701.58a: disguise and cloak give it ward {2}.
    pub(crate) fn has_ward(self) -> bool {
        matches!(self, FaceDown::Disguise | FaceDown::Cloak)
    }

    /// Rules 701.40b / 701.58b: a manifested or cloaked creature card may
    /// be turned face up for its mana cost.
    fn by_mana_cost(self) -> bool {
        matches!(self, FaceDown::Manifest | FaceDown::Cloak)
    }

    /// How it was turned face down, as the log message
    /// `log-face-down-onto-battlefield` selects its words.
    fn log_key(self) -> &'static str {
        match self {
            FaceDown::Morph => "morph",
            FaceDown::Disguise => "disguise",
            FaceDown::Manifest => "manifest",
            FaceDown::Cloak => "cloak",
            FaceDown::UntilItActs
            | FaceDown::Stated { .. }
            | FaceDown::NotedSpell { .. }
            | FaceDown::Land { .. } => "stated",
        }
    }

    /// Whether it's a land rather than a creature, for what it's called.
    pub(crate) fn is_land(self) -> bool {
        matches!(self, FaceDown::Land { .. })
    }
}

/// Rules 708.2a / 702.37a / 702.168a / 701.40a / 701.58a: the face-down
/// characteristics: a 2/2 creature with no text, no name, no subtypes and
/// no mana cost (so no color, 105.2c), with ward {2} for disguise and cloak.
pub fn characteristics(kind: FaceDown) -> CardDefinition {
    let mut c = CardDefinition::no_characteristics();
    // Rules 708.2 / 305.6: the layers give it its type's mana ability.
    if let FaceDown::Land { land_type } = kind {
        c.types = vec![CardType::Land];
        c.subtypes = vec![land_type.name().to_string()];
        return c;
    }
    c.types = vec![CardType::Creature];
    c.power = Some(2);
    c.toughness = Some(2);
    // Rule 708.2: the characteristics the effect lists.
    if let FaceDown::Stated {
        power,
        toughness,
        artifact,
        subtype,
    } = kind
    {
        c.subtypes = subtype.iter().map(|t| t.as_str().to_string()).collect();
        c.power = Some(power);
        c.toughness = Some(toughness);
        if artifact {
            c.types = vec![CardType::Artifact, CardType::Creature];
        }
    }
    if let FaceDown::NotedSpell { power, toughness } = kind {
        c.power = Some(power);
        c.toughness = Some(toughness);
        c.abilities = noted_spell_abilities().into();
    }
    if kind.has_ward() {
        c.abilities = vec![Ability::ward("{2}", 0)].into();
    }
    c
}

/// The abilities of a `FaceDown::NotedSpell`.
fn noted_spell_abilities() -> Vec<Ability> {
    use crate::ability::{Instead, ProposedEvent, StaticAbility};
    vec![
        // Rule 707.13.
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            crate::effect::Effect::CastCopyOfNotedCard,
        )
        .with_text("Whenever this creature deals combat damage to a player, you may create a copy of the card with the noted name. You may cast the copy without paying its mana cost."),
        // Rule 614.1a.
        Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::LeavesBattlefield {
                what: ObjectFilter::attached_self(),
            },
            instead: Instead::Exile,
        }),
    ]
}

thread_local! {
    /// The four sets of face-down characteristics, built once per thread.
    static CHARACTERISTICS: [Arc<CardDefinition>; 4] = [
        Arc::new(characteristics(FaceDown::Morph)),
        Arc::new(characteristics(FaceDown::Disguise)),
        Arc::new(characteristics(FaceDown::Manifest)),
        Arc::new(characteristics(FaceDown::Cloak)),
    ];
}

/// `characteristics`, shared.
pub(crate) fn characteristics_arc(kind: FaceDown) -> Arc<CardDefinition> {
    let index = match kind {
        FaceDown::Morph | FaceDown::UntilItActs => 0,
        FaceDown::Disguise => 1,
        FaceDown::Manifest => 2,
        FaceDown::Cloak => 3,
        FaceDown::Stated { .. } | FaceDown::NotedSpell { .. } | FaceDown::Land { .. } => {
            return Arc::new(characteristics(kind));
        }
    };
    CHARACTERISTICS.with(|c| c[index].clone())
}

impl GameObject {
    /// Rules 707.2 / 708.2: this object's copiable values: its card (with
    /// any copy effect applied, 707.3) or, while it's a face-down spell or
    /// permanent, the face-down characteristics. Status isn't copied: a
    /// flipped permanent's are the flip card's, unflipped
    /// (`mechanics::flip`).
    pub fn copiable_values(&self) -> Arc<CardDefinition> {
        crate::mechanics::flip::half(self.values_after_layer_1(), false)
    }

    /// Rule 613.2c: what the later layers start from: its copiable values,
    /// with the half of a flip card its status gives it (710.2).
    pub fn values_after_layer_1(&self) -> Arc<CardDefinition> {
        match (self.face_down_as, &self.copiable_as_it_left) {
            // Rule 731.2e: a merged permanent's face-up components' abilities
            // too.
            (Some(kind), _) => self.with_face_up_components(characteristics_arc(kind)),
            // Rule 608.2h: last known information keeps them apart.
            (None, Some(card)) => card.clone(),
            (None, None) => self.card.clone(),
        }
    }

    /// What to call this object where players read it (the log, an
    /// ability's source): its name, or, face down, nothing that tells what
    /// it is (708.5): one of the engine's names, which `i18n::card_name`
    /// shows.
    pub fn display_name(&self) -> &str {
        match (self.face_down, self.face_down_as, self.zone) {
            (true, Some(_), Zone::Stack) => FACE_DOWN_SPELL,
            (true, Some(k), _) if k.is_land() => FACE_DOWN_LAND,
            (true, Some(_), _) => FACE_DOWN_CREATURE,
            (true, None, _) => FACE_DOWN_CARD,
            _ => &self.card.name,
        }
    }

    /// `display_name` as a message value: the card's name, or face
    /// down the words for it (708.5).
    pub(crate) fn name_arg(&self) -> Arg {
        name_arg(self.display_name())
    }
}

/// What `GameObject::display_name` calls a face-down object (708.5).
const FACE_DOWN_SPELL: &str = "a face-down spell";
const FACE_DOWN_CREATURE: &str = "a face-down creature";
const FACE_DOWN_LAND: &str = "a face-down land";
const FACE_DOWN_CARD: &str = "a face-down card";

/// A name kept as `GameObject::display_name` gave it (an ability's
/// source's) as a message value: a face-down object's words as their
/// message, any other as a card name.
pub(crate) fn name_arg(name: &str) -> Arg {
    match name {
        FACE_DOWN_SPELL => msg!("log-face-down-spell").into(),
        FACE_DOWN_CREATURE => msg!("log-face-down-creature").into(),
        FACE_DOWN_LAND => msg!("log-face-down-land").into(),
        FACE_DOWN_CARD => msg!("log-face-down-card").into(),
        _ => Arg::name(name),
    }
}

impl Trigger {
    /// "When this [permanent] is turned face up" (rules 708.8, 702.37e:
    /// it has the ability once it's face up). The permanent is the extra
    /// object.
    pub fn turned_face_up() -> Trigger {
        Trigger::On(EventFilter::new(EventKind::TurnedFaceUp).object(ObjectFilter::attached_self()))
    }
}

impl Ability {
    /// "As this permanent is turned face up, [effect]" (rule 708.11).
    pub fn as_turned_face_up(effect: crate::effect::Effect) -> Ability {
        Ability::Static(crate::ability::StaticAbility::AsTurnedFaceUp {
            effect: Box::new(effect),
        })
    }
}

/// Rule 406.3a: whether `card`, exiled face down, is turned face up just
/// before `player` announces they're playing it: they may look at it (406.3b)
/// or an effect lets them play it.
pub(crate) fn turns_up_to_play(s: &GameState, player: PlayerId, card: ObjectId) -> bool {
    s.object(card)
        .is_some_and(|o| o.face_down && o.face_down_as.is_none() && o.zone == Zone::Exile)
        && (s.visible_to(card, player) || s.permissions_to_play(player, card).next().is_some())
}

/// Rule 406.3a: turns it face up, if [`turns_up_to_play`] says so. An illegal
/// play is undone with everything else (734.1).
pub(crate) fn turn_up_to_play(s: &mut GameState, player: PlayerId, card: ObjectId) {
    if turns_up_to_play(s, player, card)
        && let Some(o) = s.object_mut(card)
    {
        o.face_down = false;
        o.turned_up_to_play = true;
    }
}

/// Rules 708.4 / 702.37c / 702.168b: the card `card` is being cast face
/// down with the alternative cost in the payment (`Morph` or `Disguise`),
/// which its ability must allow: it's turned face down before anything
/// about the spell is checked, so only the face-down characteristics are
/// evaluated (702.37c: effects and prohibitions apply to a spell with
/// those). Does nothing for any other payment.
pub(crate) fn begin_casting(
    s: &mut GameState,
    card: ObjectId,
    payment: &Payment,
) -> Result<(), InvalidAction> {
    let kind = match payment.alternative {
        Some(AlternativeCost::Morph) => FaceDown::Morph,
        Some(AlternativeCost::Disguise) => FaceDown::Disguise,
        _ if pending_face_down_cast(s, card) => FaceDown::UntilItActs,
        _ => return Ok(()),
    };
    let obj = s.object(card).ok_or(InvalidAction::NoSuchObject(card))?;
    // Rules 702.37d / 702.168c: only the ability lets a card be cast face
    // down; 702.37a / 702.168a: it functions wherever the card could be
    // cast from.
    let allowed = s.ability_list(card).iter().any(|a| {
        matches!((a, kind), (Ability::Morph { .. }, FaceDown::Morph))
            || (kind == FaceDown::Disguise && a.is_disguise())
    }) || kind == FaceDown::UntilItActs;
    if !allowed || obj.face_down {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!(
                "errors-cant-cast-face-down",
                card = crate::i18n::Arg::name(&obj.card.name)
            ),
        });
    }
    let o = s.object_mut(card).expect("exists");
    o.face_down = true;
    o.face_down_as = Some(kind);
    Ok(())
}

/// Whether the pending decision is to cast `card` face down
/// (`EffectChoice::CastIfAble::face_down`).
pub(crate) fn pending_face_down_cast(s: &GameState, card: ObjectId) -> bool {
    matches!(
        &s.pending,
        Some(crate::state::Decision::EffectChoice {
            choice: crate::state::EffectChoice::CastIfAble { card: c, or, face_down: true, .. },
            ..
        }) if *c == card || or.contains(&card)
    )
}

/// Rules 614.1a / 708.8: the permanent `id` would assign or deal damage, be
/// dealt damage or become tapped: one cast face down until it does
/// (`FaceDown::UntilItActs`) is turned face up, and then does.
pub(crate) fn turn_up_first(s: &mut GameState, id: ObjectId) {
    if turns_up_first(s, id)
        && let Some(controller) = s.object(id).map(|o| o.controller)
    {
        turn_up(s, controller, id, false);
    }
}

/// Whether `turn_up_first` would turn `id` face up.
pub(crate) fn turns_up_first(s: &GameState, id: ObjectId) -> bool {
    s.object(id)
        .is_some_and(|o| o.is_on_battlefield() && o.face_down_as == Some(FaceDown::UntilItActs))
}

/// Rules 702.37a / 702.168a: casting face down costs {3} rather than the
/// mana cost (118.9a).
pub(crate) fn cost() -> (ManaCost, Vec<crate::ability::Cost>) {
    (ManaCost::parse("{3}").expect("valid cost"), vec![])
}

/// Rules 701.40a / 701.58a / 708.3: turns `card` face down (`kind`: how)
/// and puts it onto the battlefield under `controller`'s control. Rules
/// 701.40f / 701.58f: if it can't enter the battlefield it stays where it
/// was, face up. Rule 110.5b: `tapped`, it enters tapped. Returns the
/// permanent.
pub(crate) fn put_onto_battlefield(
    s: &mut GameState,
    card: ObjectId,
    controller: PlayerId,
    kind: FaceDown,
    tapped: bool,
) -> Option<ObjectId> {
    let o = s.object_mut(card)?;
    // Rule 708.2b: a face-down permanent can't be turned face down again.
    if o.zone == Zone::Battlefield {
        return None;
    }
    o.face_down = true;
    o.face_down_as = Some(kind);
    o.put_onto_battlefield_tapped = tapped;
    let noted = o
        .card
        .oracle_id
        .clone()
        .filter(|_| matches!(kind, FaceDown::NotedSpell { .. }));
    let entered = crate::engine::zones::move_to_battlefield(s, card, controller, false);
    match entered {
        Some(id) => {
            if let Some(o) = s.object_mut(id).filter(|o| o.is_on_battlefield()) {
                o.noted_card = noted;
            }
            // Rule 614.1a: an effect may have sent it elsewhere instead.
            if s.object(id).is_some_and(|o| o.is_on_battlefield()) {
                s.log(msg!(
                    "log-face-down-onto-battlefield",
                    player = s.player_arg(controller),
                    kind = kind.log_key()
                ));
            }
            Some(id)
        }
        None => {
            if let Some(o) = s.object_mut(card) {
                o.face_down = false;
                o.face_down_as = None;
                o.put_onto_battlefield_tapped = false;
            }
            None
        }
    }
}

/// Rule 708.9: `old` (as it was) left the battlefield or the stack face
/// down, now `new` in `to`; its owner reveals it to all players as it
/// moves (a spell resolving into a permanent stays face down). In a
/// hidden zone it's revealed until the effect moving it is complete.
pub(crate) fn left_face_down(s: &mut GameState, old: &GameObject, new: ObjectId, to: Zone) {
    let left = matches!(old.zone, Zone::Battlefield | Zone::Stack);
    let Some(card) = s.object(new).map(|o| o.card.name.clone()).filter(|_| left) else {
        return;
    };
    if to == Zone::Battlefield {
        return;
    }
    // One of a merged permanent's components may be face down under a
    // face-up one.
    let what = match old.face_down_as {
        Some(_) => old.name_arg(),
        None => name_arg(FACE_DOWN_CARD),
    };
    s.log(msg!("log-revealed-as", what = what, card = Arg::name(card)));
    if matches!(to, Zone::Hand(_) | Zone::Library(_)) {
        crate::visibility::show(s, &[new], None, crate::visibility::RevealEnds::Effect);
    }
}

/// One way to turn a face-down permanent face up (rule 708.7): the
/// `GameAction::TurnFaceUp` payment's alternative cost and the mana it
/// pays.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FaceUpCost {
    /// `Morph`, `Disguise`, or none for its mana cost.
    pub alternative: Option<AlternativeCost>,
    /// The cost, with any reduction applied (118.7a) and its X, if any,
    /// still to be chosen.
    pub cost: ManaCost,
    /// The morph cost is a megamorph cost (rule 702.37b).
    pub mega: bool,
    /// "Morph—Reveal a [filter] card in your hand" (rule 701.20a): the
    /// card revealed is named in the payment (`AdditionalCost::Reveal`).
    pub reveal: Option<crate::target::ObjectFilter>,
    /// "Morph—[non-mana costs]" (rules 702.37a, 118.3): named in the
    /// payment's `additional` as an activated ability's are.
    pub costs: Vec<crate::ability::Cost>,
}

/// The cards in `player`'s hand that may be revealed for `way`'s reveal
/// cost (rule 701.20a), for the face-down permanent `id`.
pub fn reveal_candidates(
    s: &GameState,
    player: PlayerId,
    id: ObjectId,
    way: &FaceUpCost,
) -> Vec<ObjectId> {
    let Some(filter) = &way.reveal else {
        return vec![];
    };
    s.player(player)
        .hand
        .iter()
        .copied()
        .filter(|c| {
            crate::engine::targets::matches_ignoring_zone(
                s,
                filter,
                *c,
                Asker::new(player, Some(id)),
            )
        })
        .collect()
}

impl FaceUpCost {
    /// Rules 702.168e / 107.3: the cost has an X, chosen as the special
    /// action is taken (`GameAction::TurnFaceUp`'s `x`).
    pub fn has_x(&self) -> bool {
        self.cost.x_count() > 0
    }
}

/// Rule 118.7: a morph cost with what "all morph costs cost {N} more" adds.
fn morph_cost(s: &GameState, cost: &ManaCost) -> ManaCost {
    let _layers = s.layer_session();
    let more: u32 = s
        .static_sources()
        .flat_map(|o| s.active_statics(o))
        .map(|st| match st {
            crate::ability::StaticAbility::MorphCostIncrease(n) => n,
            _ => 0,
        })
        .sum();
    let mut cost = cost.clone();
    casting::increase_generic(&mut cost, more);
    cost
}

/// The cost of turning the face-down permanent `id` (its card `card`, face
/// down as `kind`) face up the way `alternative` says (see
/// [`turn_face_up`]), for X = `x`; a reduction of the cost (118.7a) is
/// computed now, for its controller with it as "this".
fn face_up_cost(
    s: &GameState,
    id: ObjectId,
    card: &CardDefinition,
    kind: FaceDown,
    alternative: Option<AlternativeCost>,
    x: u32,
) -> Result<FaceUpCost, InvalidAction> {
    let found = |cost: ManaCost, mega: bool| FaceUpCost {
        alternative,
        cost,
        mega,
        reveal: None,
        costs: vec![],
    };
    match alternative {
        // Rules 702.37e / 701.40c / 701.58c: its morph cost if it were face
        // up (a megamorph cost is a morph cost, 702.37b).
        Some(AlternativeCost::Morph) => card
            .abilities
            .iter()
            .find_map(|a| match a {
                Ability::Morph {
                    cost,
                    mega,
                    reveal,
                    costs,
                } => Some(FaceUpCost {
                    reveal: reveal.clone(),
                    costs: costs.clone(),
                    ..found(morph_cost(s, cost), *mega)
                }),
                _ => None,
            })
            .ok_or_else(|| InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!("errors-no-morph-cost"),
            }),
        // Rules 702.168d / 701.40d / 701.58d: its disguise cost.
        Some(AlternativeCost::Disguise) => card
            .abilities
            .iter()
            .find_map(|a| match a {
                Ability::Disguise(cost) => Some(found(cost.clone(), false)),
                // Rule 118.7a: "this cost is reduced by {1} for each ...",
                // generic mana only (an X counts as the generic mana it
                // was chosen to be, 107.3).
                Ability::DisguiseCostsLess { cost, less } => {
                    let controller = s.object(id).map_or(PlayerId(0), |o| o.controller);
                    let n = s.evaluate_amount(less, controller, Some(id)).max(0) as u32;
                    let mut cost = cost.clone();
                    casting::reduce_generic_with_x(&mut cost, n, x);
                    Some(found(cost, false))
                }
                _ => None,
            })
            .ok_or_else(|| InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!("errors-no-disguise-cost"),
            }),
        // Rules 701.40b / 701.58b: a manifested or cloaked permanent whose
        // card is a creature card with a mana cost, for that cost.
        None => match (&card.mana_cost, kind.by_mana_cost() && card.is_creature()) {
            (Some(cost), true) => Ok(found(cost.clone(), false)),
            _ => Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!("errors-face-up-not-for-mana-cost"),
            }),
        },
        Some(_) => Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-face-up-which-cost"),
        }),
    }
}

/// Rule 708.7: the ways `player` may turn their face-down permanent `id`
/// face up now with the special action (116.2b), each as
/// `GameAction::TurnFaceUp` takes it, whether or not the mana is there to
/// pay it; none if it isn't a face-down permanent they control or it can't
/// be turned face up (101.2).
pub fn face_up_costs(s: &GameState, player: PlayerId, id: ObjectId) -> Vec<FaceUpCost> {
    let Some(obj) = s.object(id) else {
        return vec![];
    };
    let Some(kind) = obj.face_down_as.filter(|_| obj.is_on_battlefield()) else {
        return vec![];
    };
    if obj.controller != player || s.cant_be_turned_face_up(id) {
        return vec![];
    }
    [
        Some(AlternativeCost::Morph),
        Some(AlternativeCost::Disguise),
        None,
    ]
    .into_iter()
    .filter_map(|alternative| face_up_cost(s, id, &obj.card, kind, alternative, 0).ok())
    .collect()
}

/// Rules 116.2b / 708.7: `player` turns their face-down permanent `id`
/// face up, a special action any time they have priority. The payment's
/// alternative cost says how: `Morph` pays its morph cost (702.37e; with
/// megamorph, 702.37b, it gets a +1/+1 counter as it's turned face up),
/// `Disguise` its disguise cost (702.168d), none its mana cost, for a
/// manifested or cloaked creature card (701.40b, 701.58b). What it has
/// "if it were face up" is its card (with copy effects, 708.10). `x` is
/// the value chosen for an X in that cost (702.168e, 107.3); the permanent
/// keeps it for its other abilities.
pub(crate) fn turn_face_up(
    s: &mut GameState,
    player: PlayerId,
    id: ObjectId,
    payment: &Payment,
    x: u32,
) -> Result<(), InvalidAction> {
    let obj = s.object(id).ok_or(InvalidAction::NoSuchObject(id))?;
    let Some(kind) = obj.face_down_as.filter(|_| obj.is_on_battlefield()) else {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-not-face-down"),
        });
    };
    if obj.controller != player {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-not-your-permanent"),
        });
    }
    // Rules 708.7 / 101.2: "it can't be turned face up" wins.
    if s.cant_be_turned_face_up(id) {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-cant-turn-face-up"),
        });
    }
    let card = obj.card.clone();
    let way = face_up_cost(s, id, &card, kind, payment.alternative, x)?;
    // Rule 107.3: X is chosen only for a cost that has one.
    let has_x = card_cost_has_x(&card, payment.alternative);
    if x > 0 && !has_x {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-cost-has-no-x"),
        });
    }
    // Rules 702.37e / 701.20a: a morph cost that reveals a card names it
    // in the payment; the card stays in its owner's hand.
    let revealed = match (&way.reveal, payment.additional.as_slice()) {
        (None, []) => None,
        (Some(_), [crate::action::AdditionalCost::Reveal(card)])
            if reveal_candidates(s, player, id, &way).contains(card) =>
        {
            Some(*card)
        }
        (Some(_), _) => {
            return Err(InvalidAction::CannotPayCost {
                reason: crate::i18n::msg!("errors-name-reveal"),
            });
        }
        // Rule 118.3: a morph cost's other parts are named in the payment.
        (None, _) if !way.costs.is_empty() => None,
        (None, _) => {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!("errors-face-up-only-cost"),
            });
        }
    };
    let payer = CostPayer {
        player,
        source: id,
        payment,
        x,
        kind: casting::AbilityPayKind::default(),
        paying: CostFor::Other,
        life_beside: 0,
        targets: &[],
    };
    payer.check(s, &way.costs)?;
    // Rule 106.6: mana spendable only to turn permanents face up, or only
    // in one of these ways: paying a morph cost (702.37e), or a manifested
    // creature's mana cost (701.40b).
    let purpose = match (payment.alternative, kind) {
        (Some(AlternativeCost::Morph), _) => crate::mana::SpecialActionKind::MorphCost,
        (None, FaceDown::Manifest) => crate::mana::SpecialActionKind::ManifestedManaCost,
        _ => crate::mana::SpecialActionKind::TurnFaceUp,
    };
    casting::pay_special_action_mana(
        s,
        player,
        &way.cost,
        x,
        payment,
        PaymentPurpose::SpecialAction(purpose),
        Some(id),
    )?;
    // Rules 118.3 / 601.2h: what the mana abilities used can't pay these.
    payer.pay(s, &way.costs)?;
    if let Some(card) = revealed {
        s.log(crate::i18n::msg!(
            "log-reveals",
            player = s.player_arg(player),
            card = s.name_arg(card)
        ));
        crate::visibility::show(s, &[card], None, crate::visibility::RevealEnds::Effect);
    }
    // Rules 702.37f / 702.168e: the X chosen as the special action was taken is the
    // X of the permanent's other abilities.
    if has_x && let Some(o) = s.object_mut(id) {
        o.x = x;
    }
    turn_up(s, player, id, way.mega);
    Ok(())
}

/// Whether the printed cost `alternative` names on `card` has an X (before
/// any reduction, which may turn a chosen X into generic mana).
fn card_cost_has_x(card: &CardDefinition, alternative: Option<AlternativeCost>) -> bool {
    card.abilities.iter().any(|a| match (a, alternative) {
        (Ability::Morph { cost, .. }, Some(AlternativeCost::Morph))
        | (Ability::Disguise(cost), Some(AlternativeCost::Disguise))
        | (Ability::DisguiseCostsLess { cost, .. }, Some(AlternativeCost::Disguise)) => {
            cost.x_count() > 0
        }
        _ => false,
    }) || (alternative.is_none() && card.mana_cost.as_ref().is_some_and(|c| c.x_count() > 0))
}

/// Rule 708.8: `player` turns the face-down permanent `id` face up: its
/// copiable values revert; it's the same object, so effects on it keep
/// applying and it doesn't enter again (613.7f: it gets a new timestamp);
/// `GameEvent::TurnedFaceUp`. `mega`: its megamorph cost was paid
/// (702.37b). Does nothing to a permanent that isn't face down or can't be
/// turned face up (708.7, 101.2). Returns whether it was turned.
fn turn_up(s: &mut GameState, player: PlayerId, id: ObjectId, mega: bool) -> bool {
    let Some(o) = s
        .object(id)
        .filter(|o| o.is_on_battlefield() && o.face_down_as.is_some())
    else {
        return false;
    };
    let name = o.card.name.clone();
    if s.cant_be_turned_face_up(id) {
        return false;
    }
    // Rules 701.40g / 701.58g / 304.4 / 307.4: an instant or sorcery card
    // is revealed and stays face down; nothing triggers.
    // Rule 731.2g: nor a merged permanent with such a component.
    let no_permanent =
        |c: &CardDefinition| c.has_type(CardType::Instant) || c.has_type(CardType::Sorcery);
    if no_permanent(&o.card) || o.any_component(no_permanent) {
        s.log(msg!(
            "log-revealed-stays-face-down",
            what = o.name_arg(),
            card = Arg::name(name.clone())
        ));
        crate::visibility::show(s, &[id], None, crate::visibility::RevealEnds::Effect);
        return false;
    }
    let timestamp = s.next_timestamp;
    s.next_timestamp += 1;
    let o = s.object_mut(id).expect("exists");
    o.face_down = false;
    o.face_down_as = None;
    crate::mechanics::merge::turned_face(o);
    o.timestamp = timestamp;
    s.log(msg!(
        "log-turns-face-up",
        player = s.player_arg(player),
        card = Arg::name(name.clone())
    ));
    // Rules 702.37b / 614.1e / 708.11: "as this permanent is turned face
    // up, put a +1/+1 counter on it if its megamorph cost was paid".
    if mega {
        crate::engine::resolve::put_counters(
            s,
            id,
            &crate::object::CounterKind::PlusOnePlusOne,
            1,
            player,
        );
    }
    // Rule 708.11: an "as this enters or is turned face up" choice is made
    // while it's being turned face up (before anything else happens, as
    // its "as this enters" choices would be); the rest follows it.
    if crate::engine::zones::has_face_up_choice(s, id) {
        crate::engine::zones::await_face_up_choice(s, id, player);
        return true;
    }
    finish_turning_face_up(s, player, id);
    true
}

/// Rule 708.11: the rest of turning the permanent `id` face up, once its
/// "as this is turned face up" choices are made: its "as this is turned
/// face up" effects, then `GameEvent::TurnedFaceUp`.
pub(crate) fn finish_turning_face_up(s: &mut GameState, player: PlayerId, id: ObjectId) {
    // Rule 708.11: "as this is turned face up" abilities it has once face
    // up are applied while it's turned face up, before anything triggers.
    let actions: Vec<crate::effect::Effect> = s
        .ability_list(id)
        .iter()
        .filter_map(|a| match a {
            Ability::Static(crate::ability::StaticAbility::AsTurnedFaceUp { effect }) => {
                Some((**effect).clone())
            }
            _ => None,
        })
        .collect();
    for effect in actions {
        let controller = s.object(id).map_or(player, |o| o.controller);
        let ctx = crate::state::ResolutionContext::new(controller, id);
        crate::engine::resolve::execute(s, &effect, &ctx);
    }
    triggers::fire(
        s,
        GameEvent::TurnedFaceUp {
            object: id,
            player: Some(player),
        },
    );
}

/// Rules 708.2a-b / 613.7f: "turn [these permanents] face down" by an
/// effect (`Effect::TurnFaceDown`): each face-up permanent becomes a 2/2
/// face-down creature with no text, name, subtypes or mana cost
/// (`FaceDown::Stated`: only a morph or disguise cost of its own turns it
/// face up, 702.37e) and gets a new timestamp. A face-down one is
/// unaffected (708.2b), and so is one represented by a double-faced (712.13)
/// or meld card (713.7). Returns the permanents turned face down.
pub(crate) fn turn_face_down(s: &mut GameState, ids: &[ObjectId], kind: FaceDown) -> Vec<ObjectId> {
    let mut turned = vec![];
    for id in ids {
        if !s
            .object(*id)
            .is_some_and(|o| o.is_on_battlefield() && !o.face_down && !two_sided(o))
        {
            continue;
        }
        let name = s.object(*id).expect("exists").card.name.clone();
        let timestamp = s.next_timestamp;
        s.next_timestamp += 1;
        let o = s.object_mut(*id).expect("exists");
        o.face_down = true;
        o.face_down_as = Some(kind);
        crate::mechanics::merge::turned_face(o);
        o.timestamp = timestamp;
        s.log(msg!("log-turns-face-down", card = Arg::name(name)));
        turned.push(*id);
    }
    // Rules 611.2b / 708.8: a copy effect lasting "until this is turned
    // face down" ends now, so its face-up values are its own again.
    if !turned.is_empty() {
        crate::engine::zones::end_lapsed_durations(s);
    }
    turned
}

/// Rules 712.13 / 713.7: whether the permanent is a double-faced or meld
/// card itself, whatever it's a copy of.
fn two_sided(o: &crate::object::GameObject) -> bool {
    let own = o.original_card.as_ref().unwrap_or(&o.card);
    let two_sided = |c: &CardDefinition| c.is_double_faced() || (c.meld.is_some() && !c.is_token);
    // Rule 731.2j: nor does a merged permanent with such a component.
    two_sided(own) || o.any_component(two_sided)
}

/// Rule 708.8: "turn [these permanents] face up" by an effect
/// (`Effect::TurnFaceUp`): no cost is paid; each face-down one that may be
/// turned face up is (708.7). Returns the permanents turned face up.
pub(crate) fn turn_face_up_by_effect(
    s: &mut GameState,
    player: PlayerId,
    ids: &[ObjectId],
) -> Vec<ObjectId> {
    ids.iter()
        .copied()
        .filter(|id| turn_up(s, player, *id, false))
        .collect()
}
