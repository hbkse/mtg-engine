//! Casting (rules 601, 118.8-118.9, 608.2g): whether a card can be cast
//! now, what casting it asks the client for beyond targets and mana, and
//! the pending decision that lets cards be cast as an effect resolves.
//!
//! [`can_cast`] answers by trying the cast: for each way of casting the
//! card (its modes, a gift promised or not, each alternative cost, X for
//! targets naming it) it builds the action a client would send with the
//! first legal targets and the first candidates for each cost, and asks
//! [`auto_payment`](super::auto_payment) for mana sources, which tries each
//! candidate with `apply`. So "castable" means `apply` accepts a cast.

use super::costs::{
    Attempt, CostChoice, CostChoiceKind, cost_choices, cost_choices_with_x, first_payment,
    harmonize_candidates, makes_mana, teamwork_payment,
};
use super::describe::{
    and_list, comma_list, costs_list, describe_ability, describe_cost, describe_costs,
    describe_filter_plural, uncapitalized,
};
use super::mana::find_payment_with_keyword_payers;
use super::targets::{first_legal_targets_preferring, multi_mode_specs, names_x, spell_specs};
use super::{activated_form_of, as_adventure, as_half, back_face_up, combinations, transformed_up};
use crate::ability::{Ability, Cost, Keyword};
use crate::action::{AdditionalCost, AlternativeCost, ApplyFlags, GameAction, Payment};
use crate::card::{CardDefinition, SplitHalf};
use crate::effect::{Condition, OfferedCost};
use crate::engine::asker::Asker;
use crate::engine::casting::objects_paid;
use crate::event::GameEvent;
use crate::i18n::{self, Arg, tr};
use crate::ids::{ObjectId, PlayerId};
use crate::mana::{ManaCost, ManaSymbol};
use crate::state::{AllowedCost, Decision, EffectChoice, GameState};
use crate::target::{FilterZone, TargetSpec};
use crate::zone::Zone;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// How many candidates `can_cast` tries per way of casting.
const CAN_CAST_BUDGET: usize = 2_000;

/// Whether the card `object` can be cast right now by its owner: some mode,
/// some legal targets, some way of paying (its mana cost, flashback, an
/// alternative cost, "without paying its mana cost", Phyrexian life) and
/// some mana sources make `CastSpell` legal, cast normally, as its
/// Adventure (rule 716.3) or prototyped (rule 719.3; `cast_info`'s
/// `prototype` says whether that way can), transformed for its disturb
/// cost (702.146a) or converted (702.162a), for its overload, cleave or
/// bestow cost (702.96a, 702.148a, 702.103a), or a split card as either half (rule
/// 709.3; `cast_info`'s `halves` says which); with `back_face`, casting a
/// modal double-faced card's back face (rule 712.8b). With `half`, only
/// casting a split card as that half.
pub fn can_cast(
    state: &GameState,
    object: ObjectId,
    back_face: bool,
    half: Option<SplitHalf>,
) -> bool {
    cast_action(state, object, back_face, half).is_some()
}

/// The cast [`can_cast`] found: a `CastSpell` for `object` (first legal
/// targets, the first candidates for each cost, mana sources found by
/// [`auto_payment`](super::auto_payment)) that `apply` accepts; `None` when
/// it can't be cast now. A client may offer it as a one-click cast, unless
/// a source it pays with gives something up (`ManaSource::costs`, "Sacrifice
/// a creature: Add ..."): it does only when nothing else pays, to say the
/// card can be cast, and what to give up is the player's choice.
/// Rule 702.146a: an action `apply` accepts that casts `object` transformed
/// from its owner's graveyard for its disturb cost (`AlternativeCost::Disturb`;
/// its back face's targets, the first legal ones), if it can be now.
pub fn disturb_action(state: &GameState, object: ObjectId) -> Option<GameAction> {
    castable(state, object, Way::Transformed(AlternativeCost::Disturb))
}

/// Rule 702.162a: an action `apply` accepts that casts `object` converted
/// for its More Than Meets the Eye cost
/// (`AlternativeCost::MoreThanMeetsTheEye`; its back face's targets, the
/// first legal ones), if it can be now.
pub fn converted_action(state: &GameState, object: ObjectId) -> Option<GameAction> {
    castable(
        state,
        object,
        Way::Transformed(AlternativeCost::MoreThanMeetsTheEye),
    )
}

/// Rule 702.148a: an action `apply` accepts that casts `object` for its
/// cleave cost (`AlternativeCost::Cleave`; the cleaved text's targets, the
/// first legal ones), if it can be now.
pub fn cleave_action(state: &GameState, object: ObjectId) -> Option<GameAction> {
    castable(state, object, Way::TextChanged(AlternativeCost::Cleave))
}

/// Rule 702.96a: an action `apply` accepts that casts `object` for its
/// overload cost (`AlternativeCost::Overload`; no targets, 702.96b), if it
/// can be now.
pub fn overload_action(state: &GameState, object: ObjectId) -> Option<GameAction> {
    castable(state, object, Way::TextChanged(AlternativeCost::Overload))
}

/// Rule 702.103a: an action `apply` accepts that casts `object` bestowed for
/// its bestow cost (`AlternativeCost::Bestow`; a bestowed Aura spell
/// targeting the first creature it may legally enchant), if it can be now.
pub fn bestow_action(state: &GameState, object: ObjectId) -> Option<GameAction> {
    castable(state, object, Way::Bestow)
}

/// Rule 702.140a: an action `apply` accepts that casts `object` for its
/// mutate cost (`AlternativeCost::Mutate`; the first creature it may legally
/// target), if it can be now.
pub fn mutate_action(state: &GameState, object: ObjectId) -> Option<GameAction> {
    castable(state, object, Way::Mutate)
}

/// Rule 702.102a: an action `apply` accepts that casts `object` (a split
/// card with fuse in its owner's hand) as a fused split spell
/// (`CastSpell.fused`; both halves' targets, the first legal ones), if it
/// can be now.
pub fn fused_action(state: &GameState, object: ObjectId) -> Option<GameAction> {
    castable(state, object, Way::Fused)
}

pub fn cast_action(
    state: &GameState,
    object: ObjectId,
    back_face: bool,
    half: Option<SplitHalf>,
) -> Option<GameAction> {
    let id = object;
    let turned = turned_up(state, id);
    let state = turned.as_ref().unwrap_or(state);
    let split = state
        .object(id)
        .is_some_and(|o| o.card.split.is_some() && !o.face_down);
    if back_face {
        castable(state, id, Way::BackFace)
    } else if let Some(h) = half {
        castable(state, id, Way::Half(h))
    } else if split {
        SplitHalf::BOTH
            .into_iter()
            .find_map(|h| castable(state, id, Way::Half(h)))
    } else {
        // Rule 118.9: then for an alternative cost that changes what's cast
        // (transformed for disturb, 702.146a; the changed text for overload
        // or cleave, 702.96a / 702.148a; an Aura spell for bestow, 702.103b;
        // a mutating creature spell, 702.140a), which a card may be castable
        // for when it isn't otherwise (from a graveyard; with no targets;
        // when only that cost can be paid).
        let abilities = state.ability_list(id);
        let has = |f: fn(&Ability) -> bool| abilities.iter().any(f);
        let ways = [
            (Way::Normal, true),
            (Way::Adventure, true),
            (Way::Prototyped, true),
            (
                Way::Transformed(AlternativeCost::Disturb),
                has(|a| matches!(a, Ability::Disturb(_))),
            ),
            (
                Way::Transformed(AlternativeCost::MoreThanMeetsTheEye),
                has(|a| matches!(a, Ability::MoreThanMeetsTheEye(_))),
            ),
            (
                Way::TextChanged(AlternativeCost::Overload),
                has(|a| matches!(a, Ability::Overload { .. })),
            ),
            (
                Way::TextChanged(AlternativeCost::Cleave),
                has(|a| matches!(a, Ability::Cleave { .. })),
            ),
            // Rule 702.103a: from a graveyard "using its bestow ability".
            (Way::Bestow, has(|a| matches!(a, Ability::Bestow { .. }))),
            (Way::Mutate, has(|a| matches!(a, Ability::Mutate(_)))),
        ];
        drop(abilities);
        ways.into_iter()
            .filter(|(_, may)| *may)
            .find_map(|(way, _)| castable(state, id, way))
    }
}

/// Every way `object` can be cast now, by whichever of its faces or halves:
/// for each, an action `apply` accepts.
pub(crate) fn casts(state: &GameState, object: ObjectId) -> impl Iterator<Item = GameAction> {
    std::iter::once_with(move || cast_action(state, object, false, None))
        .chain(
            [
                Way::BackFace,
                Way::Half(SplitHalf::Left),
                Way::Half(SplitHalf::Right),
                Way::Adventure,
                Way::Bestow,
                Way::Mutate,
            ]
            .into_iter()
            .map(move |way| castable(state, object, way)),
        )
        .flatten()
}

/// Rule 406.3a: the state with `id`, a card exiled face down, turned face up
/// as the player it lets play it would begin to; `None` for any other card.
fn turned_up(state: &GameState, id: ObjectId) -> Option<GameState> {
    use crate::mechanics::face_down;
    let player = caster(state, id);
    face_down::turns_up_to_play(state, player, id).then(|| {
        let mut turned = state.clone();
        face_down::turn_up_to_play(&mut turned, player, id);
        turned
    })
}

/// Rules 300.2a / 712.9: whether `object` can never be cast, only played as
/// a land: a land card without an Adventure (716.3d), a face that isn't a
/// land, or an ability letting it be cast face down (708.4).
pub(crate) fn only_a_land(state: &GameState, object: ObjectId) -> bool {
    let turned = turned_up(state, object);
    let state = turned.as_ref().unwrap_or(state);
    let Some(o) = state.object(object) else {
        return false;
    };
    let back_is_spell = o.card.is_modal_double_faced()
        && !crate::mechanics::double_faced::back_face_is_land(&o.card);
    o.card.is_land()
        && o.card.inset_spell.is_none()
        && !back_is_spell
        && !casts_face_down(state, object)
}

/// Rules 708.4 / 702.37c / 702.168b: it has morph or disguise.
fn casts_face_down(state: &GameState, object: ObjectId) -> bool {
    state
        .ability_list(object)
        .iter()
        .any(|a| matches!(a, Ability::Morph { .. }) || a.is_disguise())
}

/// Rules 601.3 / 118.8: what "you may cast this card from your graveyard by
/// [costs] in addition to paying its other costs" adds for `object`, in a
/// graveyard: from the abilities it has now, granted ones too (613.1f:
/// "instant and sorcery cards in your graveyard have retrace"). Nothing when
/// the first ability letting it be cast from there asks for nothing more, as
/// `engine::casting` reads them.
fn graveyard_casting_costs(state: &GameState, object: ObjectId) -> Vec<Cost> {
    state
        .ability_list(object)
        .iter()
        .find_map(|a| match a {
            Ability::CastFromGraveyardWithCosts(costs) => Some(costs.clone()),
            Ability::MayCastThisFrom(FilterZone::Graveyard) => Some(vec![]),
            _ => None,
        })
        .unwrap_or_default()
}

/// Whether `object` can be cast now as its Adventure or Omen (rules 716.3,
/// 721.3).
pub fn can_cast_as_adventure(state: &GameState, object: ObjectId) -> bool {
    castable(state, object, Way::Adventure).is_some()
}

/// Whether `object` can be cast now prototyped (rules 702.160a, 719.3).
pub fn can_cast_prototyped(state: &GameState, object: ObjectId) -> bool {
    castable(state, object, Way::Prototyped).is_some()
}

/// A pending decision letting cards be cast as an effect resolves (rule
/// 608.2g).
struct ResolvingCast {
    /// Who casts them: the decision's player.
    player: PlayerId,
    /// The cards it lets be cast.
    cards: Vec<ObjectId>,
    /// Without paying their mana costs (`AlternativeCost::WithoutPayingManaCost`).
    free: bool,
    /// Rule 118.9: only for this, rather than the mana cost.
    cost: Option<OfferedCost>,
    /// Rule 305.1: the land cards it lets be played (`PlayLand`).
    lands: Vec<ObjectId>,
}

/// The pending decision letting cards be cast as an effect resolves
/// ("cast it if able", "you may cast the copy", "cast any number of
/// spells from among them"), if one is pending.
fn pending_resolving_cast(state: &GameState) -> Option<ResolvingCast> {
    let (player, choice) = state.pending.as_ref().and_then(Decision::effect_choice)?;
    let player = &player;
    use EffectChoice as C;
    let (cards, free, cost, lands) = match choice {
        C::CastIfAble {
            card,
            or,
            free,
            cost,
            land,
            ..
        } => (
            std::iter::once(card).chain(or).copied().collect(),
            *free,
            cost.clone(),
            if *land { vec![*card] } else { vec![] },
        ),
        C::CastCopy { copy, free } => (vec![*copy], *free, None, vec![]),
        C::CastOneOfCopies {
            copies,
            paying_costs,
            ..
        } => (copies.clone(), !paying_costs, None, vec![]),
        C::CastAnyOf {
            cards, free, lands, ..
        } => (cards.clone(), *free, None, lands.clone()),
        // Every other choice is listed (no `_` arm), so a new one fails to
        // compile here until someone decides whether it lets cards be cast.
        C::Discard { .. }
        | C::DiscardToLibrary { .. }
        | C::SacrificeOrDiscard { .. }
        | C::Behold { .. }
        | C::Blight { .. }
        | C::Sacrifice { .. }
        | C::TopOrBottom { .. }
        | C::MutateOver { .. }
        | C::TapAnyNumber { .. }
        | C::Untap { .. }
        | C::NewTargets { .. }
        | C::SeparatePiles { .. }
        | C::ChoosePile { .. }
        | C::GrantPlay { .. }
        | C::ChooseObjects { .. }
        | C::Scry { .. }
        | C::Fateseal { .. }
        | C::Surveil { .. }
        | C::ChooseCards { .. }
        | C::FromOutsideGame { .. }
        | C::RevealFromOutsideGame { .. }
        | C::ChooseRevealedFromOutsideGame { .. }
        | C::SearchWithOutsideGame { .. }
        | C::ChooseFoundCards { .. }
        | C::RemoveCounters { .. }
        | C::CounterKind { .. }
        | C::AttackTarget { .. }
        | C::Fight { .. }
        | C::DamageRecipient { .. }
        | C::ChangeText { .. }
        | C::ChangeCreatureType { .. }
        | C::CreatureTypeAmong { .. }
        | C::CreatureTypeOtherThan { .. }
        | C::CreatureType
        | C::CardName { .. }
        | C::Color
        | C::CardType
        | C::PermanentType
        | C::CardTypeAmong { .. }
        | C::FriendOrFoe { .. }
        | C::Colors
        | C::Number { .. }
        | C::NumberAmong { .. }
        | C::Vote { .. }
        | C::BidLife { .. }
        | C::ActivateManaAbilities { .. }
        | C::ChooseDungeon { .. }
        | C::ChooseRoom { .. }
        | C::BasicLandType
        | C::LandType
        | C::PlaneswalkerType
        | C::NonbasicLandType
        | C::SecondBasicLandType
        | C::DivideDamage { .. }
        | C::DistributeCounters { .. }
        | C::HybridMana { .. }
        | C::OrderTimestamps { .. }
        | C::OrderCards { .. }
        | C::ArrangeGraveyard { .. }
        | C::LibraryPositions { .. }
        | C::ChoiceOf { .. }
        | C::ApplyReplacement { .. }
        | C::AssignItsDamageYourself { .. }
        | C::Optional { .. }
        | C::Proliferate { .. }
        | C::ChooseCost { .. }
        | C::PayCost { .. } => return None,
    };
    Some(ResolvingCast {
        player: *player,
        cards,
        free,
        cost,
        lands,
    })
}

/// The pending decision's permission to cast `id` as an effect resolves.
fn resolving_cast(state: &GameState, id: ObjectId) -> Option<ResolvingCast> {
    pending_resolving_cast(state).filter(|r| r.cards.contains(&id))
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

/// A pending decision to cast cards as an effect resolves (rule 608.2g).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct PendingCast {
    /// The cards it lets be cast (`CastSpell` naming one).
    pub cards: Vec<ObjectId>,
    /// Those of `cards` that can be cast now (`can_cast` for each), some
    /// way: a creature card may be offered for its Adventure alone, and a
    /// modal double-faced card for its back face.
    pub castable: Vec<ObjectId>,
    /// Rule 305.1: "you may play lands ... from among them": the land
    /// cards it lets be played (`PlayLand` naming one).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lands: Vec<ObjectId>,
    /// Those of `lands` that can be played now (rules 305.2-305.3: on
    /// your turn, with a land play left), tried with `apply`. Rule
    /// 712.9: a modal double-faced card is listed when either face
    /// that's a land can be played; `playable_back_faces` says which
    /// can be by their back face (`PlayLand` with `back_face`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub playable_lands: Vec<ObjectId>,
    /// Those of `lands` whose back face can be played now (rule 712.9).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub playable_back_faces: Vec<ObjectId>,
    /// "Cast it if able" while it can be: declining (`ChooseOption` 0) is
    /// refused (rules 608.2g, 118.8c). False for "you may cast", and for a
    /// card that can't be cast.
    pub required: bool,
    /// `Payment::alternative` for the cast: the offered cost's
    /// (`Offered`, `Miracle`, `Madness`), else `WithoutPayingManaCost` when it's cast
    /// without paying its mana cost; null to pay its mana cost.
    pub alternative: Option<AlternativeCost>,
    /// Rule 118.9: the mana the offered cost asks for rather than the mana
    /// cost ("{R}" for miracle {R}); null when it asks for none.
    pub mana: Option<String>,
    /// Rule 107.3a: the least X that may be chosen for that mana ("X can't
    /// be 0": 1).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub min_x: u32,
    /// The offered cost's other parts ("discard a card"), answered in
    /// `Payment.additional` like additional costs.
    pub costs: Vec<CostChoice>,
    /// How it's cast, in words: "Casting it without paying its mana cost",
    /// "Casting it for its miracle cost {R}" (702.94a), "Casting it for its
    /// madness cost {1}{R}" (702.35a), "Casting it rather than paying its
    /// mana cost: {1}, discard a card" (118.9); `None` for its mana cost.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// The pending decision to cast cards as an effect resolves (Spelltwine's
/// copies, "you may cast that card by discarding a card rather than paying
/// its mana cost", miracle, madness): which cards, whether each can be cast, whether
/// it must be (declining is tried with `apply`), and which cost applies.
/// `None` when no such decision is pending.
pub fn pending_cast(state: &GameState) -> Option<PendingCast> {
    let r = pending_resolving_cast(state)?;
    let castable: Vec<ObjectId> = r
        .cards
        .iter()
        .copied()
        .filter(|c| {
            [false, true]
                .into_iter()
                .any(|back| can_cast(state, *c, back, None))
        })
        .collect();
    let decline = GameAction::ChooseOption {
        player: r.player,
        option: 0,
    };
    let required = crate::apply(state, decline, &ApplyFlags::NONE).is_err();
    let costs = match (&r.cost, r.cards.first()) {
        (Some(o), Some(card)) => cost_choices(state, r.player, *card, &o.other),
        _ => vec![],
    };
    let plays = |card: ObjectId, back_face: bool| {
        let play = GameAction::play_land(r.player, card)
            .back_face(back_face)
            .build();
        crate::apply(state, play, &ApplyFlags::NONE).is_ok()
    };
    let playable_back_faces: Vec<ObjectId> = r
        .lands
        .iter()
        .copied()
        .filter(|card| plays(*card, true))
        .collect();
    let playable_lands = r
        .lands
        .iter()
        .copied()
        .filter(|card| playable_back_faces.contains(card) || plays(*card, false))
        .collect();
    Some(PendingCast {
        cards: r.cards.clone(),
        castable,
        lands: r.lands.clone(),
        playable_lands,
        playable_back_faces,
        required,
        alternative: match &r.cost {
            Some(o) => Some(o.alternative),
            None if r.free => Some(AlternativeCost::WithoutPayingManaCost),
            None => None,
        },
        mana: r
            .cost
            .as_ref()
            .filter(|o| !o.mana.symbols.is_empty())
            .map(|o| offered_mana(state, r.cards[0], o)),
        min_x: r.cost.as_ref().map_or(0, |o| o.min_x),
        description: match &r.cost {
            Some(o) => {
                let mana = (!o.mana.symbols.is_empty()).then(|| offered_mana(state, r.cards[0], o));
                Some(match o.alternative {
                    AlternativeCost::Miracle => tr!(
                        "cast-pending-miracle",
                        mana = mana.unwrap_or_else(|| "{0}".into())
                    ),
                    AlternativeCost::Madness => tr!(
                        "cast-pending-madness",
                        mana = mana.unwrap_or_else(|| "{0}".into())
                    ),
                    _ => {
                        // Each of its other parts as the choice it asks
                        // for, or, with nothing to choose ("pay {E}"), as
                        // the cost.
                        let other = o.other.iter().map(|c| {
                            r.cards
                                .first()
                                .and_then(|card| {
                                    cost_choices(state, r.player, *card, std::slice::from_ref(c))
                                        .into_iter()
                                        .next()
                                })
                                .map_or_else(
                                    || uncapitalized(&super::describe::describe_cost(c)),
                                    |choice| choice.description,
                                )
                        });
                        let parts: Vec<String> = mana.into_iter().chain(other).collect();
                        if parts.is_empty() {
                            tr!("cast-pending-free")
                        } else {
                            tr!("cast-pending-rather", costs = comma_list(parts))
                        }
                    }
                })
            }
            None if r.free => Some(tr!("cast-pending-free")),
            None => None,
        },
        costs,
    })
}

/// Who would cast `id`: the player a resolving effect lets cast it (608.2g),
/// the player a play permission names (rule 601.3:
/// "you may play that card", even one another player owns), the player with
/// priority for a card in a graveyard they may play from as though it were
/// theirs, else its owner.
pub(crate) fn caster(state: &GameState, id: ObjectId) -> PlayerId {
    resolving_cast(state, id)
        .map(|r| r.player)
        .or_else(|| {
            let by = state.playing_by.filter(|by| by.card == id);
            by.map(|by| by.player)
        })
        .or_else(|| {
            let mut permissions = state.play_permissions.iter();
            permissions.find(|p| p.card == id).map(|p| p.player)
        })
        .or_else(|| {
            let zone = state.object(id)?.zone;
            state
                .priority
                .filter(|p| state.in_graveyard_to_play_from(*p, zone))
        })
        .or_else(|| {
            // Another player's card a static ability lets them play ("you
            // may play cards you don't own from exile").
            let owner = state.object(id)?.owner;
            state
                .priority
                .filter(|p| *p != owner && state.static_play_permission(*p, id).is_some())
        })
        .or_else(|| state.object(id).map(|o| o.owner))
        .unwrap_or(PlayerId(0))
}

/// How the queries offer an alternative cost (rule 118.9) to the client
/// and try it in `can_cast`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AlternativeRoute {
    /// Tried with the costs it adds (`costs_of` in `castable`); the engine
    /// refuses it where it doesn't apply. Offered as `CastInfo::flashback`,
    /// `CastInfo::alternative` or a `keyword_costs` entry.
    WithItsCosts,
    /// A keyword's (`mechanics::keyword_alternatives`) asking only for
    /// mana: the messages of the `keyword_costs` entry's name and of what
    /// it does, and for one casting it face down, of what it's cast as.
    KeywordMana {
        keyword: &'static str,
        note: &'static str,
        face_down: Option<&'static str>,
    },
    /// A keyword's returning a permanent you control to its owner's hand
    /// (`mechanics::return_candidates`): the messages of the name and of
    /// the permanent.
    KeywordReturn {
        keyword: &'static str,
        returned: &'static str,
    },
    /// Rule 702.180a: harmonize, tapping up to one creature.
    Harmonize,
    /// Rule 702.119a: emerge, sacrificing a creature.
    Emerge,
    /// Rule 702.196a: beam me up, from the graveyard, each instance with
    /// the creatures it may return (`mechanics::beam_me_up`).
    BeamMeUp,
    /// Rule 702.173a: freerunning, each instance with the parts of its cost
    /// that aren't mana (`mechanics::freerunning`).
    Freerunning,
    /// Rules 702.146a / 702.162a: disturb and More Than Meets the Eye,
    /// casting the card with its back face up (`Way::Transformed`).
    Transformed,
    /// Rules 702.148a / 702.96a: cleave or overload, cast with its changed
    /// text (`Way::TextChanged`).
    TextChanged,
    /// Rule 702.103a: bestow, cast as a bestowed Aura spell targeting a
    /// creature (`Way::Bestow`).
    Bestow,
    /// Rule 702.140a: mutate, cast as a mutating creature spell targeting a
    /// creature (`Way::Mutate`).
    Mutate,
    /// Rule 118.9: a static ability of a permanent allows it (each one a
    /// `keyword_costs` entry with its `instance`; an ability's is
    /// `AbilityInfo::alternative`).
    Allowed,
    /// Only as an effect resolves (`EffectChoice::CastIfAble::cost`), never
    /// through `can_cast` or `cast_info`.
    AsAnEffectResolves,
}

/// Rule 702.120a: a spell's escalate cost (`CastInfo::escalate`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct EscalateInfo {
    /// The cost as printed: "{1}{W}", "Discard a card".
    pub cost: String,
    /// What its parts that aren't mana ask for, for one extra mode (a
    /// discard, a creature to tap); each further extra mode asks again
    /// (creatures tapped are named together in one `Tap`).
    pub costs: Vec<CostChoice>,
    /// "Escalate—{1}{W}: paid for each mode beyond the first".
    pub label: String,
}

/// Rule 702.42a: a modal spell's entwine cost (`CastInfo::entwine`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct EntwineInfo {
    /// The cost as printed: "{2}", "Sacrifice two lands".
    pub cost: String,
    /// What its parts that aren't mana ask for, answered in
    /// `Payment.additional`.
    pub costs: Vec<CostChoice>,
    /// "Entwine—{2}: choose every mode".
    pub label: String,
}

/// Rule 702.47a: a card in hand that can be spliced onto the spell
/// (`CastInfo::splice`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SpliceOption {
    /// The card, revealed with `AdditionalCost::Splice`.
    pub card: ObjectId,
    /// Its splice cost: "{1}{R}", "Sacrifice two Mountains".
    pub cost: String,
    /// What the cost's parts that aren't mana ask for, answered in
    /// `Payment.additional` after what the spell's own costs ask for.
    pub costs: Vec<CostChoice>,
    /// "Splice Glacial Ray onto it ({1}{R})".
    pub label: String,
}

/// Every alternative cost; `alternative_route` says how each is offered
/// (`queries_casting` checks this lists every variant).
pub const ALTERNATIVE_COSTS: [AlternativeCost; 32] = [
    AlternativeCost::Flashback,
    AlternativeCost::Printed,
    AlternativeCost::WithoutPayingManaCost,
    AlternativeCost::Offered,
    AlternativeCost::Miracle,
    AlternativeCost::Madness,
    AlternativeCost::Sneak,
    AlternativeCost::WebSlinging,
    AlternativeCost::Evoke,
    AlternativeCost::Allowed,
    AlternativeCost::Warp,
    AlternativeCost::Mayhem,
    AlternativeCost::Airbend,
    AlternativeCost::Foretell,
    AlternativeCost::LifeEqualToManaValue,
    AlternativeCost::WaterbendManaValue,
    AlternativeCost::Morph,
    AlternativeCost::Disguise,
    AlternativeCost::Impending,
    AlternativeCost::Bestow,
    AlternativeCost::Mutate,
    AlternativeCost::Harmonize,
    AlternativeCost::Emerge,
    AlternativeCost::Blitz,
    AlternativeCost::Dash,
    AlternativeCost::Freerunning,
    AlternativeCost::Disturb,
    AlternativeCost::MoreThanMeetsTheEye,
    AlternativeCost::Escape,
    AlternativeCost::Cleave,
    AlternativeCost::Overload,
    AlternativeCost::BeamMeUp,
];

/// Whether anything in this game could let `id` be cast for `alternative`,
/// one with its costs (`AlternativeRoute::WithItsCosts`): `false` only when
/// casting it for that cost can't work, found without trying.
pub(crate) fn could_be_offered(
    state: &GameState,
    id: ObjectId,
    alternative: AlternativeCost,
) -> bool {
    use AlternativeCost as A;
    let Some(o) = state.object(id) else {
        return true;
    };
    let in_hand = matches!(o.zone, crate::zone::Zone::Hand(_));
    // Rule 118.9: the kind of ability whose cost it is.
    let ability = match alternative {
        A::Flashback => "Flashback",
        A::Printed => "AlternativeCost",
        A::Warp => "Warp",
        A::Blitz => "Blitz",
        A::Dash => "Dash",
        A::Mayhem => "Mayhem",
        A::Escape => "Escape",
        // Rule 702.143e: or the cost it had as it was foretold.
        A::Foretell if o.foretell_cost.is_none() => "Foretell",
        // Rule 701.65a: an airbent card, in exile.
        A::Airbend => return o.airbent || !in_hand,
        // Rules 118.9b / 701.67a: what an effect requires of a card it lets
        // be cast: from another zone, or as it resolves.
        A::LifeEqualToManaValue | A::WaterbendManaValue => {
            return !in_hand || state.pending.is_some();
        }
        _ => return true,
    };
    state.card_table.says(ability)
        // An effect may give an ability no definition has written out.
        || state.has_granted_abilities()
        || !super::mana::in_table(state, o)
        || !state.static_sources().all(|o| super::mana::in_table(state, o))
}

/// How `alternative` is offered. Every alternative cost is listed (no `_`
/// arm), so a new one fails to compile here until someone decides how a
/// client pays it.
fn alternative_route(alternative: AlternativeCost) -> AlternativeRoute {
    use AlternativeCost as A;
    use AlternativeRoute as R;
    match alternative {
        A::Flashback
        | A::Printed
        | A::WithoutPayingManaCost
        | A::Warp
        | A::Blitz
        | A::Dash
        | A::Mayhem
        | A::Airbend
        | A::Foretell
        | A::Escape
        | A::LifeEqualToManaValue
        | A::WaterbendManaValue => R::WithItsCosts,
        // Rule 702.74a: the permanent is sacrificed as it enters.
        A::Evoke => R::KeywordMana {
            keyword: "cast-keyword-evoke",
            note: "cast-note-evoke",
            face_down: None,
        },
        // Rule 702.176a: it enters with time counters.
        A::Impending => R::KeywordMana {
            keyword: "cast-keyword-impending",
            note: "cast-note-impending",
            face_down: None,
        },
        // Rules 702.37a-c / 708.4: cast face down for {3}.
        A::Morph => R::KeywordMana {
            keyword: "cast-keyword-morph",
            note: "cast-note-morph",
            face_down: Some("cast-face-down-morph"),
        },
        // Rules 702.168a-b: face down, with ward {2}.
        A::Disguise => R::KeywordMana {
            keyword: "cast-keyword-disguise",
            note: "cast-note-disguise",
            face_down: Some("cast-face-down-disguise"),
        },
        // Rule 702.190a.
        A::Sneak => R::KeywordReturn {
            keyword: "cast-keyword-sneak",
            returned: "cast-returned-sneak",
        },
        // Rule 702.188a.
        A::WebSlinging => R::KeywordReturn {
            keyword: "cast-keyword-web-slinging",
            returned: "cast-returned-web-slinging",
        },
        A::Harmonize => R::Harmonize,
        A::Emerge => R::Emerge,
        A::BeamMeUp => R::BeamMeUp,
        A::Freerunning => R::Freerunning,
        A::Disturb | A::MoreThanMeetsTheEye => R::Transformed,
        A::Cleave | A::Overload => R::TextChanged,
        A::Bestow => R::Bestow,
        A::Mutate => R::Mutate,
        A::Allowed => R::Allowed,
        // Rules 118.9 / 702.94a: named by the resolving effect's decision.
        A::Offered | A::Miracle | A::Madness => R::AsAnEffectResolves,
    }
}

/// A way of casting a card, as `castable` tries it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Way {
    Normal,
    /// Rule 712.8b: a modal double-faced card's back face.
    BackFace,
    /// Rules 716.3 / 721.3: as its Adventure or Omen.
    Adventure,
    /// Rule 709.3: that half of a split card.
    Half(SplitHalf),
    /// Rule 719.3: prototyped.
    Prototyped,
    /// Rules 702.146a / 702.162a: with its back face up, for its disturb
    /// or More Than Meets the Eye cost.
    Transformed(AlternativeCost),
    /// Rules 702.148a / 702.96a: for its cleave or overload cost, with its
    /// changed text.
    TextChanged(AlternativeCost),
    /// Rule 702.103a: for its bestow cost, as a bestowed Aura spell.
    Bestow,
    /// Rule 702.140a: for its mutate cost, as a mutating creature spell.
    Mutate,
    /// Rule 702.102a: both halves of a split card with fuse, fused.
    Fused,
}

/// How a card or ability that can't be used fails, noted as every way of
/// using it is tried: for `why_not`, which says it.
#[derive(Default)]
pub(crate) struct Tried {
    /// The alternative costs (rule 118.9; `None`: the mana cost) it may be
    /// cast for from where it is.
    pub costs: Vec<Option<AlternativeCost>>,
    /// Some legal targets were found, or it needs none.
    pub targets: std::cell::Cell<bool>,
    /// The first cost with too few objects to pay it.
    pub short: std::cell::RefCell<Option<CostChoice>>,
    /// The first of the actions refused with everything chosen for it.
    pub refused: std::cell::RefCell<Option<GameAction>>,
}

impl Tried {
    /// Notes the first of a cost's `choices` that can't be paid, with its
    /// words: one with too few objects, or the only one there is.
    pub(crate) fn note_short(&self, choices: impl FnOnce() -> Vec<CostChoice>) {
        if self.short.borrow().is_none() {
            let choices = crate::i18n::with_words(choices);
            let must: Vec<CostChoice> = choices.into_iter().filter(|c| !c.optional).collect();
            let short = must
                .iter()
                .find(|c| c.too_few())
                .or(must.first().filter(|_| must.len() == 1))
                .cloned();
            *self.short.borrow_mut() = short;
        }
    }

    pub(crate) fn note_refused(&self, action: &GameAction) {
        self.refused
            .borrow_mut()
            .get_or_insert_with(|| action.clone());
    }
}

/// Tries every way of paying to cast `id` the `way` given, and notes how
/// they fail; `None` when one doesn't.
pub(crate) fn try_to_cast(
    state: &GameState,
    id: ObjectId,
    way: Way,
    costs: Vec<Option<AlternativeCost>>,
) -> Option<Tried> {
    let tried = Tried {
        costs,
        ..Tried::default()
    };
    let cast = crate::i18n::without_words(|| {
        Attempt::each(|attempt| castable_as_is(state, id, way, attempt, Some(&tried)))
    });
    cast.is_none().then_some(tried)
}

/// Whether `id` can be cast now the `way` given: normally, as its
/// Adventure or Omen, as a modal double-faced card's back face, as that
/// half of a split card (rule 709.3), or prototyped (719.3).
fn castable(state: &GameState, id: ObjectId, way: Way) -> Option<GameAction> {
    let turned = turned_up(state, id);
    let state = turned.as_ref().unwrap_or(state);
    let each =
        |state: &GameState| Attempt::each(|attempt| castable_as_is(state, id, way, attempt, None));
    let any = || {
        each(state).or_else(|| {
            // Rule 601.3: by another permission than the one it's cast by with
            // none named (one that makes it cost less).
            let player = caster(state, id);
            super::permissions_to_name(state, player, id, way == Way::BackFace)
                .into_iter()
                .find_map(|source| each(&super::played_by(state, player, id, source)))
        })
    };
    crate::i18n::without_words(any)
}

/// [`castable`] by the permission the state names, if any, else the one the
/// engine picks, with this `attempt` at its costs. How it fails is noted in
/// `notes`.
fn castable_as_is(
    original: &GameState,
    id: ObjectId,
    way: Way,
    attempt: &Attempt,
    notes: Option<&Tried>,
) -> Option<GameAction> {
    let back_face = way == Way::BackFace;
    let adventure = way == Way::Adventure;
    let prototyped = way == Way::Prototyped;
    let transformed = match way {
        Way::Transformed(a) => Some(a),
        _ => None,
    };
    let text_changed = match way {
        Way::TextChanged(a) => Some(a),
        _ => None,
    };
    let bestow = way == Way::Bestow;
    let mutate = way == Way::Mutate;
    let fused = way == Way::Fused;
    let half = match way {
        Way::Half(h) => Some(h),
        _ => None,
    };
    // Rule 712.8c: only the face being cast is evaluated; the action
    // itself is tried on the state as it is.
    let turned;
    let state = if back_face {
        turned = back_face_up(original, id).ok()?;
        &turned
    } else if prototyped {
        // Rule 719.3a: only the prototyped values are evaluated.
        turned = as_prototyped(original, id)?;
        &turned
    } else if let Some(alternative) = text_changed {
        // Rules 702.148b / 702.96c: only the changed text is evaluated.
        turned = super::text_changed_up(original, id, alternative)?;
        &turned
    } else if bestow {
        // Rule 702.103d: only the bestowed characteristics are evaluated.
        turned = super::bestowed_up(original, id)?;
        &turned
    } else if mutate {
        // Rule 702.140a: it targets a creature.
        turned = super::mutating(original, id)?;
        &turned
    } else if fused {
        // Rule 702.102b: the fused split spell's characteristics.
        turned = super::as_fused(original, id)?;
        &turned
    } else if transformed.is_some() || super::pending_turned_cast(original, id) {
        // Rules 712.8a / 712.8c: cast transformed, only its back face is
        // evaluated (the action names the card as it is).
        turned = transformed_up(original, id)?;
        &turned
    } else if let Some(half) = half {
        // Rule 709.3a: only the half being cast is evaluated.
        turned = as_half(original, id, half)?;
        &turned
    } else if adventure {
        // Rules 716.3a / 721.3a: only the Adventure's or Omen's
        // characteristics are evaluated.
        turned = as_adventure(original, id)?;
        &turned
    } else {
        original
    };
    // Rule 601.3 (Muldrotha): of the permanent types it may be cast as,
    // the first.
    let permanent_type = permanent_type_choices(state, id).first().copied();
    let _layers = state.layer_session();
    let obj = state.object(id)?;
    // Rule 608.2g: the pending decision lets it be cast as an effect
    // resolves (no timing permission needed).
    let resolving = resolving_cast(state, id);
    // Its owner, or the player an effect lets cast it (rule 601.3).
    let player = caster(state, id);
    let timing = resolving.is_some() || (state.pending.is_none() && state.priority == Some(player));
    // Rule 300.2a: a land card isn't cast. Rule 716.3d: an Adventure on a
    // land card is cast like any spell; rules 708.4 / 702.37c / 702.168b: a
    // land with morph or disguise is cast face down, as a 2/2 creature.
    let face_down_castable = casts_face_down(state, id);
    if !timing || (obj.card.is_land() && !adventure && !face_down_castable) {
        return None;
    }
    let card = crate::engine::text::as_cast(state, &obj.card);
    // Rule 700.2e: another player chooses the mode as it's cast (not an
    // Adventure's or a back face's).
    let opponent_chooses = !back_face
        && !adventure
        && card
            .spell_ability()
            .is_some_and(|s| s.modes_chosen_by_opponent);
    // Each way of choosing modes: one mode (`mode`), or several (`modes`,
    // rule 700.2d: distinct ones, or the same one again if allowed).
    let modes: Vec<(Option<usize>, Vec<usize>)> = match card.spell_ability() {
        // Rules 700.2i / 107.1c: no mode, or any one mode within the budget
        // (more modes only add targets to find).
        Some(spell) if spell.pawprint_budget.is_some() => {
            let budget = spell.pawprint_budget.unwrap_or(0);
            std::iter::once((None, vec![]))
                .chain(
                    (0..spell.modes.len())
                        .filter(|m| spell.modes[*m].pawprints <= budget)
                        .map(|m| (None, vec![m])),
                )
                .collect()
        }
        // Rules 700.2d / 107.3a: "choose X": none, for an X of 0.
        Some(spell) if spell.choose_x => vec![(None, vec![])],
        Some(spell) if spell.choose > 1 => {
            let n = spell.choose as usize;
            // Rule 700.2d: "choose one or more" (spree, 702.172a): any
            // number of distinct modes from the fewest allowed.
            let min = spell.choose_min.map_or(n, |m| (m as usize).clamp(1, n));
            let mut ways: Vec<Vec<usize>> = (min..=n)
                .flat_map(|k| combinations(spell.modes.len(), k))
                .collect();
            if spell.same_mode_repeatable {
                ways.extend((0..spell.modes.len()).map(|m| vec![m; n]));
            }
            ways.into_iter().map(|m| (None, m)).collect()
        }
        Some(spell) if !spell.modes.is_empty() => {
            (0..spell.modes.len()).map(|m| (Some(m), vec![])).collect()
        }
        _ => vec![(None, vec![])],
    };
    // Additional costs (118.8) paid with the first candidates that work;
    // `None` when one of them can't be paid.
    let pay_first = |costs: &[Cost], x: Option<u32>| -> Option<Vec<AdditionalCost>> {
        first_payment(
            state,
            player,
            cost_choices_with_x(state, player, id, costs, x),
            x.unwrap_or(0),
            attempt,
        )
    };
    let in_graveyard = matches!(obj.zone, Zone::Graveyard(_));
    let costs_of_instance = |alternative: Option<AlternativeCost>,
                             instance: Option<usize>|
     -> Vec<Cost> {
        let mut costs: Vec<Cost> = card
            .abilities
            .iter()
            .filter_map(|a| match a {
                Ability::AdditionalCost(c) => Some(c.clone()),
                // Rule 702.34a: the rest of a flashback cost ("Flashback—
                // {1}{R}, Discard a card"), paid only when cast with it.
                Ability::FlashbackAdditionalCost(c)
                    if alternative == Some(AlternativeCost::Flashback)
                        && instance.unwrap_or(0) == 0 =>
                {
                    Some(c.clone())
                }
                _ => None,
            })
            .collect();
        // Rule 601.3: "cast this from your graveyard by [costs]".
        if in_graveyard && alternative.is_none() {
            costs.extend(graveyard_casting_costs(state, id));
            // Rule 702.133a: jump-start (granted too, 613.1f) discards a
            // card in addition.
            if crate::mechanics::jump_start::casts_from_graveyard(state, id) {
                costs.push(Cost::DiscardCard);
            }
        }
        // Rules 118.9 / 701.67a: waterbend {X}, X its mana value.
        if alternative == Some(AlternativeCost::WaterbendManaValue) {
            costs.push(Cost::Waterbend(
                crate::mechanics::waterbend::mana_value_cost(&card),
            ));
        }
        // Rules 702.185a / 702.152a: the rest of a warp or blitz cost
        // ("Warp—{B}, Pay 2 life", "Blitz—{2}{B}{B}, Pay 2 life").
        if let Some(rest) = alternative.and_then(|alt| keyword_cost_rest(state, id, alt, instance))
        {
            costs.extend(rest);
        }
        costs.extend(crate::engine::casting::costs_added_to_casting(
            state, &card, player, id,
        ));
        costs
    };
    let costs_of = |alternative: Option<AlternativeCost>| costs_of_instance(alternative, None);
    // `pay_first` for `alternative`, a failure of which is noted.
    let pay_for = |alternative: Option<AlternativeCost>, x: Option<u32>| {
        let costs = costs_of(alternative);
        let paid = pay_first(&costs, x);
        if paid.is_none()
            && let Some(notes) = notes.filter(|t| t.costs.contains(&alternative))
        {
            notes.note_short(|| cost_choices_with_x(state, player, id, &costs, x));
        }
        paid
    };
    // Each way of paying the spell's cost with its additional costs, those
    // costs naming X ("sacrifice a creature with mana value X") paid with
    // `x` (rules 107.3a / 601.2b), or with any X when it isn't announced.
    let alternatives_at = |x: Option<u32>| -> Option<Vec<WayToPay>> {
        // Rules 702.146a / 702.162a: only the disturb or More Than Meets
        // the Eye cost.
        if let Some(alternative) = transformed {
            let extra = pay_for(Some(alternative), x)?;
            return Some(vec![(Some(alternative), None, extra)]);
        }
        // Rules 702.148a / 702.96a: only the cleave or overload cost.
        if let Some(alternative) = text_changed {
            let extra = pay_for(Some(alternative), x)?;
            return Some(vec![(Some(alternative), None, extra)]);
        }
        // Rule 702.103a: only the bestow cost.
        if bestow {
            let extra = pay_for(Some(AlternativeCost::Bestow), x)?;
            return Some(vec![(Some(AlternativeCost::Bestow), None, extra)]);
        }
        // Rule 702.140a: only the mutate cost.
        if mutate {
            let extra = pay_for(Some(AlternativeCost::Mutate), x)?;
            return Some(vec![(Some(AlternativeCost::Mutate), None, extra)]);
        }
        let additional = pay_for(None, x)?;
        // Rule 118.9: each way of paying the spell's cost, with the
        // additional costs that way asks for.
        let mut alternatives: Vec<WayToPay> = std::iter::once((None, None, additional.clone()))
            .chain(
                ALTERNATIVE_COSTS
                    .into_iter()
                    .filter(|a| alternative_route(*a) == AlternativeRoute::WithItsCosts)
                    .filter(|a| could_be_offered(original, id, *a))
                    .filter_map(|a| pay_for(Some(a), x).map(|extra| (Some(a), None, extra))),
            )
            .collect();
        // Rule 118.9a: its other flashback, escape or foretell costs.
        for a in [
            AlternativeCost::Flashback,
            AlternativeCost::Escape,
            AlternativeCost::Foretell,
        ] {
            for i in later_instances(state, id, &card, a) {
                if let Some(extra) = pay_first(&costs_of_instance(Some(a), Some(i)), x) {
                    alternatives.push((Some(a), Some(i), extra));
                }
            }
        }
        // Rule 702.180a: harmonize, tapping the creature with the greatest
        // power (the greatest reduction), or of those that make no mana, or
        // none.
        if in_graveyard
            && state
                .ability_list(id)
                .iter()
                .any(|a| matches!(a, Ability::Harmonize(_)))
        {
            let creatures = harmonize_candidates(state, player);
            let power = |c: &ObjectId| state.power(*c).unwrap_or(0);
            let strongest = creatures.iter().copied().max_by_key(power);
            let idle = creatures.into_iter().filter(|c| !makes_mana(state, *c));
            let idle = idle.max_by_key(power).filter(|c| Some(*c) != strongest);
            for tapped in strongest.into_iter().chain(idle) {
                let mut extra = additional.clone();
                extra.push(AdditionalCost::Harmonize(tapped));
                alternatives.push((Some(AlternativeCost::Harmonize), None, extra));
            }
            alternatives.push((Some(AlternativeCost::Harmonize), None, additional.clone()));
        }
        // Rule 702.119a: emerge, each instance (118.9a), sacrificing the
        // permanent with the greatest mana value (the greatest reduction).
        {
            let as_cast = state.abilities_as_cast(id, player);
            for i in 0..crate::mechanics::emerge::instances(&as_cast).len() {
                if let Some(greatest) =
                    crate::mechanics::emerge::sacrifice_candidates(state, player, &as_cast, i)
                        .into_iter()
                        .max_by_key(|c| state.characteristics(*c).map_or(0, |d| d.mana_value()))
                {
                    let mut extra = additional.clone();
                    extra.push(AdditionalCost::Emerge(greatest));
                    alternatives.push((Some(AlternativeCost::Emerge), Some(i), extra));
                }
            }
        }
        // Rule 702.48a: offering, whose sacrifice may be what lets it be cast
        // now: each permanent that could be, since each reduces the cost by
        // its own mana cost, with each way of paying found so far (118.9d).
        {
            let as_cast = state.abilities_as_cast(id, player);
            for c in crate::mechanics::offering::sacrifice_candidates(state, player, &as_cast) {
                let ways: Vec<WayToPay> = alternatives
                    .iter()
                    .filter(|(_, _, a)| !a.iter().any(|a| matches!(a, AdditionalCost::Offering(_))))
                    .cloned()
                    .collect();
                for (alternative, instance, mut extra) in ways {
                    extra.push(AdditionalCost::Offering(c));
                    alternatives.push((alternative, instance, extra));
                }
            }
        }
        // Rules 702.196a-b: beam me up, each instance (118.9a), returning
        // the first creature that can pay it.
        if in_graveyard {
            let as_cast = state.abilities_as_cast(id, player);
            for i in 0..crate::mechanics::beam_me_up::instances(&as_cast).len() {
                if let Some(r) =
                    crate::mechanics::beam_me_up::return_candidates(state, player, id, Some(i))
                        .first()
                {
                    let mut extra = additional.clone();
                    extra.push(AdditionalCost::Return(*r));
                    alternatives.push((Some(AlternativeCost::BeamMeUp), Some(i), extra));
                } else if let Some(notes) =
                    notes.filter(|t| t.costs.contains(&Some(AlternativeCost::BeamMeUp)))
                {
                    let filter = crate::target::ObjectFilter::creature().you_control();
                    let returns = [Cost::ReturnMatching { filter, count: 1 }];
                    notes.note_short(|| cost_choices_with_x(state, player, id, &returns, x));
                }
            }
        }
        // Rule 702.173a: freerunning, each instance (118.9a), with the first
        // way to pay the parts of its cost that aren't mana.
        let as_cast = state.abilities_as_cast(id, player);
        if crate::mechanics::freerunning::available(state, player, id, &as_cast) {
            for (i, (_, other)) in crate::mechanics::freerunning::instances(&as_cast)
                .into_iter()
                .enumerate()
            {
                let mut costs = costs_of(None);
                costs.extend(other.iter().cloned());
                if let Some(extra) = pay_first(&costs, x) {
                    alternatives.push((Some(AlternativeCost::Freerunning), Some(i), extra));
                }
            }
        }
        // Rules 702.152a / 118.9a: each blitz after the first (among
        // `ALTERNATIVE_COSTS`): one of its own and one it's given.
        {
            let as_cast = state.abilities_as_cast(id, player);
            let blitz = crate::mechanics::blitz::instances(&as_cast);
            for (i, (_, other)) in blitz.into_iter().enumerate().skip(1) {
                let mut costs = costs_of(None);
                costs.extend(other.iter().cloned());
                if let Some(extra) = pay_first(&costs, x) {
                    alternatives.push((Some(AlternativeCost::Blitz), Some(i), extra));
                }
            }
        }
        // Rules 118.8b / 601.3c: with its optional additional cost paid (which
        // may be what lets it be cast now: "as though it had flash if you
        // behold a Dragon").
        let optional: Vec<Cost> = card
            .abilities
            .iter()
            .filter_map(|a| match a {
                Ability::OptionalAdditionalCost(c) => Some(c.clone()),
                _ => None,
            })
            .collect();
        if !optional.is_empty() {
            let mut costs = costs_of(None);
            costs.extend(optional);
            if let Some(mut extra) = pay_first(&costs, x) {
                extra.push(AdditionalCost::OptionalCost);
                alternatives.push((None, None, extra));
            }
        }
        // Rule 601.3c: "as though it had flash if you pay {2} more", which may
        // be what lets it be cast now: with each way of paying found so far.
        if card
            .abilities
            .iter()
            .any(|a| matches!(a, Ability::FlashIfPaying(_)))
        {
            for (alternative, instance, mut extra) in alternatives.clone() {
                extra.push(AdditionalCost::FlashSurcharge);
                alternatives.push((alternative, instance, extra));
            }
        }
        // Keywords' alternative costs: only mana (impending 702.176a, face
        // down for morph 702.37c and disguise 702.168b), mana and what else
        // an evoke cost has (702.74a), or returning a permanent (sneak's
        // unblocked attacker, 702.190a; web-slinging's tapped creature,
        // 702.188a) with the first that pays.
        for (alternative, instance, _, other) in
            crate::mechanics::keyword_alternatives(&state.abilities_as_cast(id, player))
        {
            match alternative_route(alternative) {
                AlternativeRoute::KeywordMana { .. } => {
                    let mut costs = costs_of(None);
                    costs.extend(other);
                    if let Some(extra) = pay_first(&costs, x) {
                        alternatives.push((Some(alternative), instance, extra));
                    }
                }
                AlternativeRoute::KeywordReturn { .. } => {
                    let returned = crate::mechanics::return_candidates(state, player, alternative);
                    if let Some(r) = returned.first() {
                        let mut extra = additional.clone();
                        extra.push(AdditionalCost::Return(*r));
                        alternatives.push((Some(alternative), instance, extra));
                    }
                }
                // Not a keyword's (tried above or below).
                AlternativeRoute::WithItsCosts
                | AlternativeRoute::Harmonize
                | AlternativeRoute::Emerge
                | AlternativeRoute::BeamMeUp
                | AlternativeRoute::Freerunning
                | AlternativeRoute::Transformed
                | AlternativeRoute::TextChanged
                | AlternativeRoute::Bestow
                | AlternativeRoute::Mutate
                | AlternativeRoute::Allowed
                | AlternativeRoute::AsAnEffectResolves => {}
            }
        }
        // Rule 118.9: the cost the resolving effect offers rather than its mana
        // cost (miracle 702.94a, "by discarding a card"), its other parts paid
        // like additional costs.
        if let Some(offered) = resolving.as_ref().and_then(|r| r.cost.as_ref()) {
            let mut costs = costs_of(None);
            costs.extend(offered.other.iter().cloned());
            if let Some(extra) = pay_first(&costs, x) {
                alternatives.push((Some(offered.alternative), None, extra));
            }
        }
        // Rule 118.9: each alternative cost a static ability allows. Its
        // parts that aren't mana ("collect evidence 10") are paid with it.
        for (i, allowed) in state
            .spell_alternative_costs(player, id)
            .into_iter()
            .enumerate()
        {
            let mut costs = costs_of(None);
            costs.extend(allowed.other);
            if let Some(extra) = pay_first(&costs, x) {
                alternatives.push((Some(AlternativeCost::Allowed), Some(i), extra));
            }
        }
        Some(alternatives)
    };
    // Rules 107.3a / 601.2b: X is announced before the costs are paid, so
    // a cost with an X besides the mana's is tried with each X (below): an
    // additional cost, or part of an alternative one (118.9: "you may exile
    // a green card with mana value X from your hand rather than pay this
    // spell's mana cost").
    let x_in_costs = std::iter::once(None)
        .chain(
            ALTERNATIVE_COSTS
                .into_iter()
                .filter(|a| could_be_offered(original, id, *a))
                .map(Some),
        )
        .any(|a| costs_of(a).iter().any(|c| c.has_x() && !c.has_x_symbol()));
    let plain_alternatives = if x_in_costs {
        None
    } else {
        Some(alternatives_at(None)?)
    };
    // Rule 702.174a: a gift may be promised (to the opponent) or not, and
    // some targets exist only one way (702.174m).
    let as_cast = state.abilities_as_cast(id, player);
    let gift_to = as_cast
        .iter()
        .any(|a| matches!(a, Ability::Gift { .. }))
        .then(|| state.players.iter().map(|p| p.id).find(|p| *p != player))
        .flatten();
    // Rules 601.2c / 601.2f: "if that spell doesn't target [a creature you
    // control], it costs {8} more to cast this way": targets that avoid the
    // increase are tried first.
    let unless_targets: Vec<(crate::target::ObjectFilter, Option<ObjectId>)> = state
        .permissions_to_play(player, id)
        .filter_map(|p| {
            p.extra_generic_unless_targets
                .clone()
                .map(|f| (f, p.source))
        })
        .collect();
    // Rule 702.166d: some targets exist only if the optional additional
    // cost is paid (bargained), or only if it isn't: the alternatives
    // paying it are tried with those targets.
    let pays_optional =
        |additional: &[AdditionalCost]| additional.contains(&AdditionalCost::OptionalCost);
    // With X unannounced, a cost naming X pays for any X.
    let alternatives = match &plain_alternatives {
        Some(plain) => plain.clone(),
        None => alternatives_at(None).unwrap_or_default(),
    };
    // Rules 601.2c / 702.33g / 702.194c: a target it has only unkicked, or
    // only without teamwork, may be the one with no legal choice, so where it
    // has one it's tried with each kicker cost and with teamwork paid too.
    let replaces = |only_if: fn(&TargetSpec) -> Option<bool>| {
        card.spell_ability().is_some_and(|spell| {
            let of_modes = spell.modes.iter().flat_map(|m| &m.targets);
            let mut specs = spell.targets.iter().chain(of_modes);
            specs.any(|spec| only_if(spec) == Some(false))
        })
    };
    let kickers = if replaces(|spec| spec.kicked) {
        crate::mechanics::kicker::kicker_costs(&card)
    } else {
        vec![]
    };
    let teamwork = crate::mechanics::teamwork::power_needed(&as_cast)
        .filter(|_| replaces(|spec| spec.teamwork));
    let or_paid = |possible: bool| std::iter::once(false).chain(possible.then_some(true));
    let mut besides: Vec<PaidBesides> = vec![];
    for teamwork in or_paid(teamwork.is_some()) {
        for kicker in std::iter::once(None).chain((0..kickers.len()).map(Some)) {
            for gift in std::iter::once(None).chain(gift_to.map(Some)) {
                for optional in or_paid(alternatives.iter().any(|(_, _, a)| pays_optional(a))) {
                    besides.push(PaidBesides {
                        gift,
                        optional,
                        kicker,
                        teamwork,
                    });
                }
            }
        }
    }
    // `additional` with what's paid `besides`, which takes none of the objects
    // paid already (rules 601.2b / 118.3); `None` where that can't be paid.
    let paid_besides = |mut additional: Vec<AdditionalCost>,
                        besides: &PaidBesides,
                        x: Option<u32>|
     -> Option<Vec<AdditionalCost>> {
        additional.extend(besides.gift.map(AdditionalCost::Gift));
        let used = |additional: &[AdditionalCost]| -> Vec<ObjectId> {
            additional.iter().flat_map(objects_paid).collect()
        };
        if let Some(i) = besides.kicker {
            let used = used(&additional);
            let (_, rest, _) = &kickers[i];
            let mut choices = cost_choices_with_x(state, player, id, rest, x);
            for choice in &mut choices {
                choice.keep(|o| !used.contains(&o));
            }
            additional.push(match kickers.len() {
                1 => AdditionalCost::Kicker { times: 1 },
                _ => AdditionalCost::KickerAt(i),
            });
            additional.extend(first_payment(
                state,
                player,
                choices,
                x.unwrap_or(0),
                attempt,
            )?);
        }
        if let Some(power) = teamwork.filter(|_| besides.teamwork) {
            let used = used(&additional);
            additional.push(AdditionalCost::Teamwork(teamwork_payment(
                state, player, power, &used, attempt,
            )?));
        }
        Some(additional)
    };
    let x_in_mana_cost = card.mana_cost.as_ref().is_some_and(|c| c.x_count() > 0);
    // Rules 601.3b / 202.3e: a permission for spells with some mana values
    // may let it be cast only with the right X.
    let x_permission = x_in_mana_cost && !matches!(obj.zone, Zone::Hand(_)) && {
        let permitted = |x| {
            state
                .static_play_permissions_as_proposed(player, id, Some(x))
                .len()
        };
        let with_none = permitted(0);
        (1..=MAX_X_TRIED).any(|x| permitted(x) > with_none)
    };
    for (mode, several) in modes {
        for besides in &besides {
            let kicked = besides.kicker.is_some();
            let specs: Vec<TargetSpec> =
                if let Some(target) = crate::mechanics::mutate::targets(obj) {
                    target
                } else if several.is_empty() {
                    spell_specs(&card, mode, kicked)
                } else {
                    multi_mode_specs(&card, &several, kicked)
                }
                .into_iter()
                .filter(|spec| spec.gift.is_none_or(|g| g == besides.gift.is_some()))
                .filter(|spec| spec.teamwork.is_none_or(|t| t == besides.teamwork))
                .filter(|spec| spec.optional_cost.is_none_or(|o| o == besides.optional))
                // Rules 702.113a-b: the payment tried isn't awakened.
                .filter(|spec| !spec.awaken)
                // Rule 601.2c: targets chosen only if it's cast under a
                // condition.
                .filter(|spec| spec.chosen_as_cast(state, caster(state, id), id))
                // Rule 601.2c: an opponent chooses that target.
                .filter(|spec| !spec.chosen_by_opponent)
                .collect();
            // Rules 107.3a / 601.2b: X is announced before targets, so a
            // target naming X ("target spell with mana value X", "X damage
            // divided") is tried with each X up to `MAX_X_TRIED`.
            // So is a spell whose cast-only condition may judge the X of its
            // mana cost ("X can't be 0", 601.2b: announced, then checked).
            let x_condition = x_in_mana_cost
                && card
                    .abilities
                    .iter()
                    .any(|a| matches!(a, Ability::CastOnly(_)));
            // Rule 107.3a: nor may the X of the cost offered be 0, for some.
            let min_x = resolving
                .as_ref()
                .and_then(|r| r.cost.as_ref())
                .map_or(0, |c| c.min_x);
            // Rule 202.3e: and one whose mana value with X = 0 leaves it no
            // legal target ("protection from mana value 3 or less").
            let more_x_for_targets = || {
                x_in_mana_cost
                    && !specs.is_empty()
                    && super::targets::first_legal_targets(
                        state,
                        &specs,
                        player,
                        id,
                        None,
                        Some(&card),
                    )
                    .is_none()
            };
            let xs: Vec<Option<u32>> = if min_x > 0 {
                (min_x..=MAX_X_TRIED).map(Some).collect()
            } else if x_in_costs
                || x_condition
                || x_permission
                || specs.iter().any(names_x)
                || more_x_for_targets()
            {
                (0..=MAX_X_TRIED).map(Some).collect()
            } else {
                vec![None]
            };
            // Where X matters only to the targets, what no mana paid for with
            // one X, none pays for with a greater one: it costs no less.
            let x_only_for_targets = !(x_in_costs || x_condition || x_permission);
            let mut unpaid: Vec<(Vec<crate::target::Target>, WayToPay)> = vec![];
            for x in xs {
                let probe;
                let at_x = match x {
                    Some(x) => {
                        probe = super::targets::with_x_announced(state, id, x);
                        &probe
                    }
                    None => state,
                };
                let avoids_increase = |t: &crate::target::Target| {
                    matches!(t, crate::target::Target::Object(o)
                    if unless_targets.iter().any(|(f, src)| {
                        crate::engine::targets::object_matches(at_x, f, *o, Asker::new(player, *src))
                    }))
                };
                // Rule 601.3d: "as though it had flash if it targets [a
                // permanent you control]": now only with such a target.
                let needs_target = |targets: &[crate::target::Target]| {
                    resolving.is_none()
                        && crate::engine::casting::needs_targets_for_flash(
                            at_x,
                            player,
                            id,
                            &card,
                            x.unwrap_or(0),
                            &Payment::default(),
                            targets,
                        )
                };
                let for_flash = needs_target(&[]);
                let preferred = |t: &crate::target::Target| {
                    avoids_increase(t) || (for_flash && !needs_target(&[*t]))
                };
                let prefer: Option<&dyn Fn(&crate::target::Target) -> bool> =
                    (for_flash || !unless_targets.is_empty()).then_some(&preferred);
                let Some(targets) = first_legal_targets_preferring(
                    at_x,
                    &specs,
                    player,
                    id,
                    x,
                    Some(&card),
                    prefer,
                ) else {
                    continue;
                };
                if let Some(notes) = notes {
                    notes.targets.set(true);
                }
                let alternatives = match &plain_alternatives {
                    Some(plain) => plain.clone(),
                    None => match alternatives_at(x) {
                        Some(at_x) => at_x,
                        None => continue,
                    },
                };
                for (alternative, instance, additional) in &alternatives {
                    if pays_optional(additional) != besides.optional {
                        continue;
                    }
                    let Some(additional) = paid_besides(additional.clone(), besides, x) else {
                        continue;
                    };
                    let tried = (
                        targets.clone(),
                        (*alternative, *instance, additional.clone()),
                    );
                    if x_only_for_targets && unpaid.contains(&tried) {
                        continue;
                    }
                    // Rule 700.2e: an opponent chooses the mode, so the
                    // cast names none (each mode's targets are tried).
                    let paid_with = |targets: &[crate::target::Target]| {
                        let action = GameAction::cast(player, id)
                            .targets(targets.to_vec())
                            .mode(if opponent_chooses { None } else { mode })
                            .modes(several.clone())
                            .back_face(back_face)
                            .adventure(adventure)
                            .fused_if(fused)
                            .prototyped_if(prototyped)
                            .permanent_type(permanent_type)
                            .permission(original.named_permission(id));
                        let action = match x {
                            Some(x) => action.x(x),
                            None => action,
                        };
                        let way = (*alternative, *instance);
                        cast_pays(original, action, half, additional.clone(), way, notes)
                    };
                    if let Some(paid) = paid_with(&targets) {
                        return Some(paid);
                    }
                    // Rules 601.2c / 601.2f: what it costs may depend on its
                    // targets ("this spell costs {3} less to cast if it
                    // targets a tapped creature"): those it costs least with.
                    let payment = Payment {
                        additional: additional.clone(),
                        alternative: *alternative,
                        alternative_instance: *instance,
                        ..Payment::default()
                    };
                    let modes: Vec<usize> = mode.into_iter().chain(several.clone()).collect();
                    let mana = |targets: &[crate::target::Target]| {
                        crate::engine::casting::spell_mana_value(
                            at_x,
                            &card,
                            id,
                            player,
                            &payment,
                            targets,
                            &modes,
                            x.unwrap_or(0),
                        )
                    };
                    let with_one = |t: &crate::target::Target| {
                        let mut with = targets.clone();
                        if let Some(first) = with.first_mut() {
                            *first = *t;
                        }
                        mana(&with)
                    };
                    let least = specs
                        .first()
                        .filter(|_| !targets.is_empty())
                        .and_then(|spec| {
                            let legal = at_x.legal_targets(spec, player, Some(id));
                            legal.iter().filter_map(with_one).min()
                        });
                    if let Some(least) = least.filter(|n| mana(&targets).is_none_or(|m| *n < m))
                        && let Some(cheaper) = first_legal_targets_preferring(
                            at_x,
                            &specs,
                            player,
                            id,
                            x,
                            Some(&card),
                            Some(&|t| with_one(t) == Some(least)),
                        )
                        && let Some(paid) = paid_with(&cheaper)
                    {
                        return Some(paid);
                    }
                    unpaid.push(tried);
                }
            }
        }
    }
    None
}

/// A way of paying a spell's cost `castable` tries: the alternative cost
/// (rule 118.9) and which instance of it (118.9a), and the additional costs
/// paid with it.
type WayToPay = (Option<AlternativeCost>, Option<usize>, Vec<AdditionalCost>);

/// What a spell's targets may depend on (rule 601.2c), paid besides its costs
/// in one of the ways `castable` tries.
#[derive(Debug)]
struct PaidBesides {
    /// Rules 702.174a / 702.174m: its gift, promised to this opponent.
    gift: Option<PlayerId>,
    /// Rules 118.8 / 702.166d: its optional additional cost (bargained).
    optional: bool,
    /// Rules 702.33a / 702.33g: this one of its kicker costs.
    kicker: Option<usize>,
    /// Rules 702.194a / 702.194c: teamwork's cost.
    teamwork: bool,
}

/// The largest X `can_cast` tries for a spell whose targets, conditions or
/// permission judge X.
const MAX_X_TRIED: u32 = 12;

/// The cast `action` (targets and modes chosen) paid with `additional` and
/// `alternative`, and some mana sources, symbols that may be paid with life
/// paid so when mana can't.
fn cast_pays(
    original: &GameState,
    action: crate::action::CastSpellBuilder,
    half: Option<SplitHalf>,
    additional: Vec<AdditionalCost>,
    (alternative, alternative_instance): (Option<AlternativeCost>, Option<usize>),
    tried: Option<&Tried>,
) -> Option<GameAction> {
    let action = action.payment(Payment {
        additional,
        alternative,
        alternative_instance,
        ..Payment::default()
    });
    let action = match half {
        Some(half) => action.half(half),
        None => action,
    }
    .build();
    let paid = find_payment_with_keyword_payers(original, &action, CAN_CAST_BUDGET)
        .ok()
        .or_else(|| castable_with_help(original, &action));
    if paid.is_none()
        && let Some(tried) = tried.filter(|t| t.costs.contains(&alternative))
    {
        tried.note_refused(&action);
    }
    paid
}

/// Rules 107.4f / 118.13: the symbols of `card`'s mana cost `player` may each
/// pay 2 life for (`ManaCost::life_symbols`).
fn life_symbols(state: &GameState, player: PlayerId, card: &CardDefinition) -> Vec<ManaSymbol> {
    card.mana_cost
        .as_ref()
        .map_or(vec![], |c| c.life_symbols(&state.life_for_mana(player)))
}

/// Rule 702.132a: `action`, the cast of a spell with assist its caster can't
/// pay for alone, asking an opponent to help, when they could pay for it
/// together: the opponent for as much as they can.
fn castable_with_help(state: &GameState, action: &GameAction) -> Option<GameAction> {
    let GameAction::CastSpell { player, card, .. } = action else {
        return None;
    };
    let assist = state
        .abilities_as_cast(card.object()?, *player)
        .contains(&Ability::assist());
    if !assist {
        return None;
    }
    state.opponents(*player).into_iter().find_map(|helper| {
        let mut asking = action.clone();
        if let GameAction::CastSpell { payment, .. } = &mut asking {
            payment.additional.push(AdditionalCost::Assist(helper));
        }
        let asked = crate::engine::apply(state, asking.clone(), &ApplyFlags::NONE).ok()?;
        let Some(Decision::Assist { generic, .. }) = asked.pending else {
            return None;
        };
        let pay = |s: &GameState, player, times| {
            let paying = GameAction::PayCost {
                player,
                payment: Some(Payment {
                    times,
                    ..Payment::default()
                }),
            };
            let paid = find_payment_with_keyword_payers(s, &paying, CAN_CAST_BUDGET).ok()?;
            crate::engine::apply(s, paid, &ApplyFlags::NONE).ok()
        };
        let helped = (1..=generic).rev().find_map(|n| pay(&asked, helper, n))?;
        pay(&helped, *player, 0).map(|_| asking)
    })
}

/// An optional life cost a permanent offers for a spell, linked to a cost
/// reduction (`StaticAbility::OptionalLifeForReduction`, rules 118.8,
/// 601.2b, 601.2f).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct LifeForReduction {
    /// The permanent offering it: name it in
    /// `AdditionalCost::LifeForReduction` to pay it.
    pub source: ObjectId,
    pub life: u32,
    /// The colored mana it reduces the cost by (only that color, 118.7).
    pub reduces: String,
    /// The choice in words: "Pay 2 life (Defiler of Faith): {W} less".
    #[serde(default)]
    pub label: String,
}

/// An optional cost of any amount of mana a permanent offers for a spell,
/// paid for counters on the permanent it becomes
/// (`StaticAbility::OptionalManaForCounters`, rules 118.8, 601.2b, 614.1c).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ManaForCounters {
    /// The permanent offering it: name it with the amount in
    /// `AdditionalCost::ManaForCounters` to pay it.
    pub source: ObjectId,
    /// The choice in words: "Pay any amount of mana (Chorus of the
    /// Conclave): that many +1/+1 counters".
    #[serde(default)]
    pub label: String,
}

/// What casting a card asks the client for, beyond targets and mana.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct CastInfo {
    /// Casting it announces X (rule 107.3a): its mana cost or an
    /// additional cost ("pay X life") has an X.
    pub has_x: bool,
    /// Rules 107.3a / 119.4: an additional cost "pay X life".
    pub x_life: bool,
    /// Rule 702.153a: casualty N as it's cast (its own or granted, 610.5);
    /// the choice is in `costs` (`Casualty`).
    pub casualty: Option<u32>,
    /// Rules 702.153a / 107.3a: casualty X: X (the action's X, in
    /// `has_x`) is chosen with it, and the creature sacrificed has power X
    /// or greater (the `Casualty` choice lists every creature, each with its
    /// power in `values`). X is chosen only when it's paid.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub casualty_x: bool,
    /// Number of modes of a modal spell (rule 700.2); 0 if not modal.
    pub modes: usize,
    /// Rule 700.2: a label per mode, in order: its line of the card's
    /// oracle text ("Untap target land.", a spree "+ {1} — ..." or
    /// pawprint "{P} — ..." line), or a short description of its effect.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mode_labels: Vec<String>,
    /// Rule 700.2e: an opponent chooses the mode ("An opponent chooses
    /// one —"): `CastSpell` names no mode, and the opponent answers
    /// `Decision::ChooseSpellMode`. Targets, if any, are those of a mode.
    pub modes_chosen_by_opponent: bool,
    pub kicker: Option<String>,
    /// Every kicker cost, in order (rule 702.33f: "kicker [A] and/or [B]":
    /// pay each with `AdditionalCost::KickerAt(i)`); one entry for a plain
    /// kicker (paid with `Kicker { times: 1 }`).
    pub kickers: Vec<String>,
    /// For each kicker cost, what it asks for besides mana ("Kicker—
    /// Sacrifice an artifact or creature", rule 702.33a), answered in
    /// `Payment.additional` when it's paid.
    pub kicker_costs: Vec<Vec<CostChoice>>,
    /// Rule 702.33c: its (only) kicker cost is a multikicker cost, paid any
    /// number of times with `AdditionalCost::Kicker { times }`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub multikicker: bool,
    /// Rules 702.175a-b: each offspring cost, in order, paid with
    /// `AdditionalCost::Offspring(i)` (each instance separately).
    pub offspring: Vec<String>,
    /// Rules 702.56a-b: each replicate cost, in order, paid any number of
    /// times with `AdditionalCost::Replicate { instance, times }` (granted
    /// replicate included).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub replicate: Vec<String>,
    /// For each replicate cost, what one payment of it asks for besides mana
    /// ("Replicate—Tap an untapped Horror you control", rule 702.56a),
    /// answered in `Payment.additional` as many times as it's paid; empty
    /// when none asks for anything.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub replicate_costs: Vec<Vec<CostChoice>>,
    /// Rule 118.8: each additional cost it may pay any number of times, in
    /// order, with `AdditionalCost::Repeatable { instance, times }`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub repeatable: Vec<String>,
    /// For each cost of `repeatable`, what it asks for besides mana, each
    /// time it's paid ("Squad—Exile four cards from your graveyard"),
    /// answered in `Payment.additional`; empty when they're all mana.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub repeatable_costs: Vec<Vec<CostChoice>>,
    /// Rule 702.27a: its buyback cost in words, paid with
    /// `AdditionalCost::Buyback`; what its parts other than mana ask for are
    /// `buyback_costs`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buyback: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub buyback_costs: Vec<CostChoice>,
    /// Rule 702.34a: its flashback cost; if it has several, they're among
    /// `keyword_costs`.
    pub flashback: Option<String>,
    /// A printed alternative cost (`AlternativeCost::Printed`) that is mana
    /// alone; one with other parts ("exile a blue card from your hand") is
    /// among `keyword_costs`, with what they ask for. Only while its
    /// condition holds (rule 118.9: "if you've cast another spell this
    /// turn").
    pub alternative: Option<String>,
    /// Rules 118.9 / 601.2h: for `alternative`, the only sources whose mana
    /// may pay it ("spend only mana produced by Treasures to cast it this
    /// way"), described ("Treasure permanents"); `auto_payment` taps only those.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alternative_mana_from: Option<String>,
    /// Rules 106.6 / 601.2h: the only sources whose mana may pay for it
    /// however it's cast ("spend only mana produced by basic lands to cast
    /// this spell"), described ("basic lands"); `auto_payment` taps only
    /// those.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mana_from: Option<String>,
    pub flash_surcharge: Option<String>,
    /// Rules 601.3 / 603.7g: it can be cast now as though it had flash both
    /// by its own ability, which says more about that, and by another
    /// effect: cast by its own with `AdditionalCost::OwnFlash`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub own_flash: bool,
    /// Rules 118.8 / 601.2b: optional life costs permanents the caster
    /// controls offer for this spell, each with the mana it reduces ("you
    /// may pay 2 life ... cost {W} less"); each one chosen is answered with
    /// `AdditionalCost::LifeForReduction(source)`.
    #[serde(default)]
    pub life_for_reduction: Vec<LifeForReduction>,
    /// Rules 118.8 / 601.2b: optional costs of any amount of mana
    /// permanents the caster controls offer for this spell, for counters on
    /// the permanent it becomes; each one paid is answered with
    /// `AdditionalCost::ManaForCounters { source, amount }` (the amount the
    /// player chooses, generic mana added to the total cost).
    #[serde(default)]
    pub mana_for_counters: Vec<ManaForCounters>,
    /// How many symbols of the mana cost may each be paid with 2 life
    /// (`Payment::phyrexian_life`): Phyrexian ones, hybrid Phyrexian ones
    /// included (rule 107.4f), and those an effect lets its caster pay life
    /// for ("for each {B} in a cost, you may pay 2 life ...").
    pub phyrexian: u32,
    /// Plot cost (702.170a), when the card can be plotted from where it is
    /// (its owner's hand, or 702.170f where a static ability lets it: the
    /// top of the library): the first of `plots`.
    pub plot: Option<String>,
    /// Every plot cost the card has there, in `GameAction::Plot.ability`
    /// order (its own, then granted ones, after "costs less" reductions);
    /// "unpayable" for one equal to a mana cost it doesn't have (118.6).
    pub plots: Vec<String>,
    /// A plotted card in exile, castable without paying its mana cost
    /// (702.170d) with `AlternativeCost::WithoutPayingManaCost`.
    pub plotted: bool,
    /// Rule 702.62a: its suspend cost ("{1}{U}"), when it can be suspended
    /// from hand now (a `Suspend` action: when it could begin to be cast,
    /// 702.62c), with `suspend_count`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suspend: Option<String>,
    /// Rule 702.62a: how many time counters suspending it puts on it;
    /// `None` with `suspend` is "Suspend X": the X chosen (`Suspend.x`, at
    /// least 1, 107.3) is that number and is part of the cost.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suspend_count: Option<u32>,
    /// Additional costs (rule 118.8) that name objects, then the optional
    /// convoke (702.51) and delve (702.66) choices.
    pub costs: Vec<CostChoice>,
    /// Rule 700.2d: how many modes are chosen (`CastSpell.modes` when more
    /// than 1; `mode` otherwise).
    pub choose: u32,
    /// Rules 700.2d / 107.3a: "Choose X —": `CastSpell.modes` has exactly as
    /// many modes as the X chosen (`CastSpell.x`), none for 0; `choose`
    /// doesn't apply.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub choose_x: bool,
    /// Rule 700.2d: the same mode may be chosen more than once.
    pub same_mode_repeatable: bool,
    /// Rule 700.2d: "choose one or more" / "choose one or both" (spree,
    /// 702.172a): the fewest of `choose` modes that may be chosen; `None`
    /// means exactly `choose`.
    pub choose_min: Option<u32>,
    /// Rule 700.2h: each mode's additional cost (spree 702.172a, tiered
    /// 702.183a), in mode order; `None` for a mode without one.
    pub mode_costs: Vec<Option<String>>,
    /// Rule 700.2i: "choose up to N {P} worth of modes": N, and `modes`
    /// (`CastSpell.modes`, none included) may be any whose `pawprints`
    /// total at most N (repeats allowed with `same_mode_repeatable`);
    /// `choose` doesn't apply.
    pub pawprint_budget: Option<u32>,
    /// Rules 700.2i / 107.18: each mode's pawprints ({P}), in mode order.
    pub pawprints: Vec<u32>,
    /// Rule 700.2d: "choose one. If [condition], choose [N] instead": N,
    /// the number of modes (`CastSpell.modes`) to choose when the condition
    /// holds (the engine judges it as the spell is cast).
    pub more_modes: Option<u32>,
    /// Rule 700.2d: "choose one. If [condition], choose one or more
    /// instead": the fewest modes chosen when the condition holds, when
    /// that's fewer than `more_modes` (one mode is then cast with `mode`).
    pub more_modes_min: Option<u32>,
    /// Abilities that work while the card is in its owner's hand (cycling,
    /// rule 702.29a; "discard this card" costs, 113.6j): activate them with
    /// `ActivateAbility` naming the card and the index.
    pub hand_abilities: Vec<HandAbility>,
    /// Rule 712.8b: a modal double-faced card's back face, which may be
    /// cast instead (`CastSpell.back_face`; ask `cast_info` with
    /// `back_face` for what casting it asks).
    pub back_face: Option<FaceInfo>,
    /// Rules 716.3 / 721.3: the card's Adventure or Omen (`kind` says
    /// which), which it may be cast as instead.
    pub adventure: Option<AdventureInfo>,
    /// Rule 709.3: a split card's two halves, one of which is
    /// chosen to cast it (`CastSpell.half`); empty for any other card.
    pub halves: Vec<HalfInfo>,
    /// Rule 702.102a: a split card with fuse in its owner's hand may be
    /// cast as both halves, a fused split spell (`CastSpell.fused`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fused: Option<FusedInfo>,
    /// Rules 702.160a / 719.3: the card's prototype, which it may be cast
    /// with instead (`CastSpell.prototyped`).
    pub prototype: Option<PrototypeInfo>,
    /// Rules 601.3 / 716.3 / 719.3: for a card with an `adventure` or a
    /// `prototype`, whether it can be cast now as neither: an effect may
    /// allow only its Adventure ("an instant or sorcery spell"). `None` for
    /// any other card.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub normally: Option<bool>,
    /// Rule 601.3 (Muldrotha: "if a card has multiple permanent types,
    /// choose one as you play it"): cast by a "permanent spell of each
    /// permanent type" permission, the types not yet used it may count as,
    /// one of which `CastSpell.permanent_type` names; or the card types, by
    /// an effect's "for each nonland card type, you may cast a spell of that
    /// type from among them". Empty when there's nothing to choose.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub permanent_types: Vec<PermanentTypeChoice>,
    /// Rule 601.3: with several effects each letting it be cast from where
    /// it is ("once each turn, you may cast [a card] from the top of your
    /// library" and "you may play cards from the top of your library"), the
    /// ones to choose from (`CastSpell.permission`), each with what casting
    /// it that way asks for; empty when there's nothing to choose. A card in
    /// hand may also be cast with none named, as cards in hand are.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub permissions: Vec<PermissionInfo>,
    /// Rule 702.194a: teamwork N as it's cast; the choice is in `costs`
    /// (`Teamwork`).
    pub teamwork: Option<u32>,
    /// Rules 700.2d / 702.194b: `more_modes` applies when it's cast using
    /// teamwork ("if this spell was cast using teamwork, choose both
    /// instead"), so the client knows whether it does as the teamwork cost
    /// is declared; its targets come from `target_options` with `teamwork`.
    pub more_modes_with_teamwork: bool,
    /// Rule 702.120a: the spell's escalate cost, paid for each mode chosen
    /// beyond the first (its mana added to the total cost, its other parts
    /// named in `Payment.additional`, once for each extra mode).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub escalate: Option<EscalateInfo>,
    /// Rules 107.3 / 601.2h: the colors of mana that may be spent on X, when
    /// the spell allows several and which ones are spent matters ("spend only
    /// black and/or red mana on X"): the player may name the color of each
    /// (`Payment::x_colors`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub x_colors: Vec<crate::mana::Color>,
    /// Rule 702.42a: the spell's entwine cost: every mode (`CastSpell.modes`)
    /// may be chosen instead of `choose`, for this additional cost.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entwine: Option<EntwineInfo>,
    /// Rule 702.47a: the cards in hand that can be spliced onto it, any
    /// number of them, each once, in the order the player chooses (702.47b):
    /// `AdditionalCost::Splice`. What they target is among
    /// `target_options` with `splice`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub splice: Vec<SpliceOption>,
    /// Rule 118.9: keywords' alternative costs the card may be cast for
    /// from where it is now (warp from hand, mayhem, airbend, foretell,
    /// "pay life equal to its mana value", sneak, web-slinging, evoke,
    /// impending, face down for morph or disguise, emerge, dash, bestow,
    /// mutate, overload, cleave, disturb from a graveyard, More Than Meets
    /// the Eye), each sent as `Payment::alternative`; only those casting it
    /// from here allows (rule 601.3). Flashback is `flashback`. A bestowed,
    /// mutating, overloaded, cleaved, disturbed or converted spell's targets
    /// are `target_options` with `bestowed`, `mutating`, `overloaded`,
    /// `cleaved` or `transformed`.
    pub keyword_costs: Vec<KeywordCostOption>,
    /// Rule 702.143a: its foretell cost, when it can be foretold from hand
    /// now (a `Foretell` action paying `foretell_action`); empty when that
    /// cost is unpayable (rule 118.6: based on the mana cost of a card with
    /// none), so it may be foretold but not cast for it.
    pub foretell: Option<String>,
    /// Rules 702.143a / 118.7a: what foretelling it costs now ({2}, less
    /// any reduction), with `foretell`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foretell_action: Option<String>,
    /// Rule 118.8b: an optional additional cost ("you may blight 1"), paid
    /// with `AdditionalCost::OptionalCost` and what its `costs` ask for.
    pub optional_cost: Option<OptionalCostInfo>,
    /// Rule 702.174a: its gift ("Gift a Treasure"), promised to an opponent
    /// with `AdditionalCost::Gift`.
    pub gift: Option<String>,
    /// Rule 702.132a: it has assist: an opponent may be asked to help pay
    /// for it, with `AdditionalCost::Assist`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub assist: bool,
    /// Rule 119.4: "pay N life or pay [mana]": the life (paid with
    /// `AdditionalCost::PayLife`) and the mana (paid otherwise).
    pub life_or_pay: Option<(u32, String)>,
    /// Every option above in words, for the cast dialog.
    #[serde(default)]
    pub labels: CastLabels,
}

/// The casting options of a [`CastInfo`] in words: the prompts and the
/// label of each choice, so a client words nothing itself. Each is present
/// exactly when its option is.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct CastLabels {
    /// Rule 712.8b: "Choose a face", with `front` and `back` ("Name
    /// {cost}") its choices.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub faces: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub front: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub back: Option<String>,
    /// Rule 709.3: "Choose a door to cast" (a Room, 709.5j) or "Choose a
    /// half to cast"; each `HalfInfo::label` is a choice.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub halves: Option<String>,
    /// Rules 716.3 / 721.3: "Cast as its Adventure, Name {cost}".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub adventure: Option<String>,
    /// Rule 601.3: "Choose the card type it's cast as"; each
    /// `PermanentTypeChoice::label` is a choice.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permanent_types: Option<String>,
    /// Rule 601.3: "Choose the effect that lets you play it"; each
    /// `PermissionInfo::label` is a choice.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permissions: Option<String>,
    /// Rule 700.2: how many modes are chosen: "Choose one", "Choose 1 to 3
    /// (2 if its condition is met)", "Choose up to {P}{P}{P} worth of
    /// modes" (700.2i), "(a mode may be chosen more than once)".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modes: Option<String>,
    /// Rule 702.194b: the same when cast using teamwork.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modes_with_teamwork: Option<String>,
    /// Rule 702.194a: "Teamwork 3: tap creatures with total power 3 or
    /// more to choose 2".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub teamwork: Option<String>,
    /// Rule 107.3a: "Choose X" ("Choose X (you pay X life)", 119.4).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub x: Option<String>,
    /// Rule 702.33: one per kicker cost, as `kickers`: "Kicker {R}".
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub kickers: Vec<String>,
    /// Rule 118.9: "Pay {..} instead of its mana cost".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alternative: Option<String>,
    /// Rules 106.6 / 601.2h: "Spend only mana produced by basic lands to
    /// cast it".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mana_from: Option<String>,
    /// Rule 119.4: "Pay 2 life instead of {B}".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub life_or_pay: Option<String>,
    /// Rule 702.175a: one per offspring cost: "Offspring {2}: create a 1/1
    /// token copy as it enters".
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub offspring: Vec<String>,
    /// Rule 702.56a: one per replicate cost: "Replicate {1}{U}: copy it for
    /// each time you pay".
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub replicate: Vec<String>,
    /// Rule 118.8: one per additional cost it may pay any number of times:
    /// "Pay {1}{G} any number of times".
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub repeatable: Vec<String>,
    /// Rule 702.27a: "Buyback {3}: return it to your hand as it resolves".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buyback: Option<String>,
    /// Rule 702.174a: "Gift a card: promise it to your opponent".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gift: Option<String>,
    /// Rule 702.132a: "Assist: ask your opponent to help pay".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assist: Option<String>,
    /// Rule 118.8b: "Also sacrifice an artifact".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub optional_cost: Option<String>,
    /// "Pay {2} more to cast it as though it had flash".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flash_surcharge: Option<String>,
    /// "Cast it as though it had flash by its own ability".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub own_flash: Option<String>,
    /// Rule 702.34a: "Casting with flashback {..}".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flashback: Option<String>,
    /// Rule 702.170d: "Casting a plotted card without paying its mana cost".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plotted: Option<String>,
    /// Rule 107.4f: with one Phyrexian symbol, "Pay 2 life for {R/P}";
    /// with several, "Phyrexian mana paid with 2 life each" (a count), or
    /// "Mana symbols paid with 2 life each" when some aren't Phyrexian.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phyrexian: Option<String>,
    /// Rule 702.143a: "Foretell {2}", with `foretell_detail` saying what
    /// it does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foretell: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foretell_detail: Option<String>,
    /// Rule 702.170a: one per plot cost, as `plots` ("Plot {1}{R}"; empty
    /// for an unpayable one), with `plot_detail` saying what it does.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub plots: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plot_detail: Option<String>,
    /// Rule 702.62a: "Suspend 4—{U}", with `suspend_detail` saying what it
    /// does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suspend: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suspend_detail: Option<String>,
}

/// A spell's optional additional cost (rule 118.8b).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct OptionalCostInfo {
    /// "Blight 1" (its parts joined by "and").
    pub description: String,
    /// What paying it asks for: every part's choice, answered together
    /// after `AdditionalCost::OptionalCost` (a `CreatureType` and the
    /// `Behold`s of that type, whose `by_creature_type` lists each type's
    /// candidates).
    pub costs: Vec<CostChoice>,
}

/// A keyword's alternative cost (rule 118.9) a card may be cast for from
/// where it is now.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct KeywordCostOption {
    /// The `Payment::alternative` that pays it.
    pub alternative: AlternativeCost,
    /// "Warp", "Mayhem", "Airbend", "Foretell", ...
    pub keyword: String,
    /// The cost, as "{1}{R}" or "{B}, Pay 2 life".
    pub cost: String,
    /// It's the only way the card may be cast from where it is (it's in a
    /// graveyard or exile because of it), so it's used without asking.
    pub required: bool,
    /// What it also asks for, answered in `Payment.additional` (sneak's
    /// unblocked attacker and web-slinging's tapped creature to return,
    /// `Return`, rules 702.190a / 702.188a).
    pub costs: Vec<CostChoice>,
    /// For `Allowed` (rule 118.9: a static ability of a permanent allowing
    /// it) and for a keyword the spell may have several times (118.9a:
    /// flashback, escape, emerge, freerunning, beam me up), the `Payment.alternative_instance` that names this one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instance: Option<usize>,
    /// The choice in words: "Warp {1}{R} instead of its mana cost", "Cast
    /// face down for {3} (morph: a 2/2 creature)"; when `required`, what
    /// the cast is: "Casting it for its mayhem cost {1}{B}".
    #[serde(default)]
    pub label: String,
    /// Rules 702.37c / 702.168b / 708.4: it casts the card face down (a
    /// land too is then cast, not played).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub face_down: bool,
}

/// A face of a double-faced card that may be cast (rule 712.8b).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct FaceInfo {
    pub name: String,
    /// Its mana cost, as "{3}{G}{W}{W}".
    pub mana_cost: String,
}

/// An adventurer card's Adventure (rule 716.2) or an omen card's Omen
/// (721.2), for a "cast as Adventure" / "cast as Omen" choice: casting it
/// that way is `CastSpell` with `adventure: true`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct AdventureInfo {
    /// "Adventure" or "Omen" (its spell type, rule 205.3k), for the label.
    pub kind: InsetKind,
    pub name: String,
    /// Its mana cost, as "{1}{W}".
    pub cost: String,
    /// Whether it can be cast as its Adventure now.
    pub castable: bool,
    /// What casting it as its Adventure asks for (its own modes, X, costs).
    pub info: Box<CastInfo>,
}

/// Which inset spell a card has: an Adventure (rule 716.2) or an Omen
/// (721.2); serialized as the name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum InsetKind {
    Adventure,
    Omen,
}

/// A type a spell may be cast as by a "permanent spell of each permanent
/// type" permission (rule 601.3, Muldrotha) or "for each nonland card type,
/// you may cast a spell of that type": casting it so is
/// `CastSpell` with `permanent_type`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct PermanentTypeChoice {
    /// `CastSpell.permanent_type`.
    pub card_type: crate::card::CardType,
    /// The choice in words: "As its creature spell".
    pub label: String,
}

/// An effect that lets a card be cast from where it is, for a "cast it by
/// this one" choice (rule 601.3): casting it so is `CastSpell` with
/// `permission`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct PermissionInfo {
    /// `CastSpell.permission`: the object whose ability or effect it is, the
    /// card itself for its own.
    pub source: ObjectId,
    /// The choice in words: that object's name.
    pub label: String,
    /// Whether the card can be cast by it now.
    pub castable: bool,
    /// What casting it by this one asks for (its costs, permanent types).
    pub info: Box<CastInfo>,
}

/// Rule 601.3: the types `id` may be cast as by a "permanent spell of each
/// permanent type" permission letting its caster cast it from where it is
/// (Muldrotha), or by a resolved effect's "for each nonland card type, you
/// may cast a spell of that type", when there are several to choose from.
pub(crate) fn permanent_type_choices(
    state: &GameState,
    id: ObjectId,
) -> Vec<crate::card::CardType> {
    let player = caster(state, id);
    if state
        .object(id)
        .is_none_or(|o| o.zone == Zone::Hand(player))
    {
        return vec![];
    }
    let by_effect = state
        .permissions_to_play(player, id)
        .filter_map(|p| Some(p.types_castable_as(&state.object(id)?.copiable_values())));
    by_effect
        .chain(
            state
                .static_play_permissions(player, id)
                .into_iter()
                .map(|p| p.permanent_types),
        )
        .find(|types| !types.is_empty())
        .filter(|types| types.len() > 1)
        .unwrap_or_default()
}

/// A half of a split card (a Room's door, rule 709.5j, too), for a "cast this
/// half" choice: casting it is `CastSpell` with `half` (rule 709.3).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct HalfInfo {
    /// `CastSpell.half`.
    pub half: SplitHalf,
    pub name: String,
    /// Its mana cost, as "{1}{W}".
    pub cost: String,
    /// Whether it can be cast as this half now.
    pub castable: bool,
    /// What casting this half asks for (its own X, costs).
    pub info: Box<CastInfo>,
    /// The choice in words: "Name {cost}".
    #[serde(default)]
    pub label: String,
}

/// A fused split spell (rule 702.102a), for a "cast both halves" choice:
/// casting it is `CastSpell` with `fused` (its targets the left half's,
/// then the right half's).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct FusedInfo {
    /// Its total mana cost, both halves' (702.102c), as "{R}{1}{G}".
    pub cost: String,
    /// Whether it can be cast fused now.
    pub castable: bool,
    /// What casting it fused asks for (both halves' targets and costs).
    pub info: Box<CastInfo>,
    /// The choice in words: "Cast both halves (fuse) {cost}".
    #[serde(default)]
    pub label: String,
}

/// A prototype card's prototype (rules 702.160a, 719.2), for a "cast
/// prototyped" choice: casting it that way is `CastSpell` with
/// `prototyped: true`, and the spell and permanent have this cost, power
/// and toughness (719.3b).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct PrototypeInfo {
    /// Its mana cost, as "{1}{W}".
    pub cost: String,
    pub power: i32,
    pub toughness: i32,
    /// Whether it can be cast prototyped now.
    pub castable: bool,
    /// What casting it prototyped asks for (its costs, as that spell).
    pub info: Box<CastInfo>,
    /// The choice in words: "Cast prototyped, {1}{W} 2/2".
    #[serde(default)]
    pub label: String,
}

/// An ability of a card in hand, for a "Cycle" button.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct HandAbility {
    pub index: usize,
    /// "Cycling {2}", or the ability's oracle text.
    pub text: String,
    /// `text` without reminder text, for a button.
    #[serde(default)]
    pub label: String,
    /// Whether it can be activated now (`can_activate`).
    #[serde(default)]
    pub available: bool,
    pub targets: usize,
    pub has_x: bool,
    pub costs: Vec<CostChoice>,
}

/// Rule 400.11b: `cast_info` for the card `player` owns outside the game at
/// `index` of their sideboard, as it's brought in to be cast
/// (`CardToPlay::Outside` in the cast).
pub fn cast_info_from_outside(
    state: &GameState,
    player: PlayerId,
    index: usize,
    back_face: bool,
) -> Result<CastInfo, String> {
    let (staged, id) = super::brought_in(state, player, index)
        .ok_or_else(|| format!("no card {index} outside the game"))?;
    cast_info(&staged, id, back_face)
}

/// Rule 400.11b: `can_cast` for the card `player` owns outside the game at
/// `index` of their sideboard: some cast naming it (`CardToPlay::Outside`) is
/// legal now, as `cast_action_from_outside` finds.
pub fn can_cast_from_outside(
    state: &GameState,
    player: PlayerId,
    index: usize,
    back_face: bool,
    half: Option<SplitHalf>,
) -> bool {
    cast_action_from_outside(state, player, index, back_face, half).is_some()
}

/// Rule 400.11b: `cast_action` for the card `player` owns outside the game
/// at `index` of their sideboard: a `CastSpell` naming it
/// (`CardToPlay::Outside`) that `apply` accepts.
pub fn cast_action_from_outside(
    state: &GameState,
    player: PlayerId,
    index: usize,
    back_face: bool,
    half: Option<SplitHalf>,
) -> Option<GameAction> {
    let (staged, id) = super::brought_in(state, player, index)?;
    cast_action(&staged, id, back_face, half)
        .filter(|a| a.player() == player)
        .map(|a| super::naming_outside(a, id, index))
}

/// Casting options for the card `object` (in hand, graveyard, exile...),
/// and for casting it as its Adventure if it has one (rule 716.3). With
/// `back_face`, what casting a modal double-faced card's back face asks
/// (rule 712.8c: only that face is evaluated).
pub fn cast_info(state: &GameState, object: ObjectId, back_face: bool) -> Result<CastInfo, String> {
    cast_info_with(state, object, back_face, HandAbilities::Listed)
}

/// [`cast_info`] without the card's abilities that aren't about casting it
/// (`CastInfo::hand_abilities`, left empty): whether each can be activated
/// takes looking for a way to pay for it.
pub fn cast_info_alone(
    state: &GameState,
    object: ObjectId,
    back_face: bool,
) -> Result<CastInfo, String> {
    cast_info_with(state, object, back_face, HandAbilities::LeftOut)
}

/// Whether `CastInfo::hand_abilities` is worked out.
#[derive(Clone, Copy, PartialEq, Eq)]
enum HandAbilities {
    Listed,
    LeftOut,
}

fn cast_info_with(
    state: &GameState,
    object: ObjectId,
    back_face: bool,
    hand: HandAbilities,
) -> Result<CastInfo, String> {
    let mut info = cast_info_by(state, object, back_face, hand)?;
    // Rule 601.3: what it asks for by each permission there is to choose.
    let player = caster(state, object);
    info.permissions = super::permissions_to_name(state, player, object, back_face)
        .into_iter()
        .map(|source| {
            let state = super::played_by(state, player, object, source);
            Ok(PermissionInfo {
                source,
                label: super::view::object_name(&state, source),
                castable: cast_action(&state, object, back_face, None).is_some(),
                info: Box::new(cast_info_by(&state, object, back_face, hand)?),
            })
        })
        .collect::<Result<_, String>>()?;
    if !info.permissions.is_empty() {
        info.labels.permissions = Some(tr!("cast-choose-permission"));
    }
    Ok(info)
}

/// [`cast_info`] by the permission the state names, if any, else the one
/// the engine picks.
fn cast_info_by(
    state: &GameState,
    object: ObjectId,
    back_face: bool,
    hand: HandAbilities,
) -> Result<CastInfo, String> {
    let up = turned_up(state, object);
    let state = up.as_ref().unwrap_or(state);
    let turned;
    let state = if back_face {
        turned = back_face_up(state, object)?;
        &turned
    } else if super::pending_turned_cast(state, object) {
        // Rule 712.8a: cast transformed, only its back face is evaluated.
        turned = transformed_up(state, object)
            .ok_or_else(|| format!("{} can't be cast transformed", object.0))?;
        &turned
    } else {
        state
    };
    let id = object;
    let mut info = cast_info_of(state, id, hand).ok_or_else(|| format!("no object {id}"))?;
    if let Some(probe) = as_adventure(state, id)
        && let Some(adventure) = cast_info_of(&probe, id, hand)
    {
        let card = &probe.object(id).expect("probed").card;
        info.adventure = Some(AdventureInfo {
            kind: if card.is_omen() {
                InsetKind::Omen
            } else {
                InsetKind::Adventure
            },
            name: card.name.clone(),
            cost: card
                .mana_cost
                .as_ref()
                .map(|c| c.to_string())
                .unwrap_or_default(),
            castable: castable(state, id, Way::Adventure).is_some(),
            info: Box::new(adventure),
        });
    }
    // Rule 709.3: a split card (a Room) is cast as one of its halves.
    for half in SplitHalf::BOTH {
        if let Some(probe) = as_half(state, id, half)
            && let Some(half_info) = cast_info_of(&probe, id, hand)
        {
            let card = &probe.object(id).expect("probed").card;
            info.halves.push(HalfInfo {
                half,
                name: card.name.clone(),
                cost: card
                    .mana_cost
                    .as_ref()
                    .map(|c| c.to_string())
                    .unwrap_or_default(),
                castable: castable(state, id, Way::Half(half)).is_some(),
                info: Box::new(half_info),
                label: super::name_and_cost(
                    &card.name,
                    &card
                        .mana_cost
                        .as_ref()
                        .map(|c| c.to_string())
                        .unwrap_or_default(),
                ),
            });
        }
    }
    // Rule 702.102a: both halves, fused, from its owner's hand.
    if let Some(probe) = super::as_fused(state, id)
        && let Some(fused_info) = cast_info_of(&probe, id, hand)
    {
        let cost = probe
            .object(id)
            .and_then(|o| o.card.mana_cost.as_ref().map(|c| c.to_string()))
            .unwrap_or_default();
        info.fused = Some(FusedInfo {
            label: tr!("cast-fused", cost = cost.clone()),
            cost,
            castable: castable(state, id, Way::Fused).is_some(),
            info: Box::new(fused_info),
        });
    }
    // Rule 709.5j: a Room's halves are its doors.
    if !info.halves.is_empty() {
        let room = state.object(id).is_some_and(|o| o.card.is_room());
        info.labels.halves = Some(if room {
            tr!("cast-choose-door")
        } else {
            tr!("cast-choose-half")
        });
    }
    if let Some(a) = &info.adventure {
        let kind = match a.kind {
            InsetKind::Adventure => tr!("cast-inset-adventure"),
            InsetKind::Omen => tr!("cast-inset-omen"),
        };
        info.labels.adventure = Some(tr!(
            "cast-as-inset",
            kind = kind,
            name = Arg::name(&a.name),
            cost = &a.cost
        ));
    }
    // Rule 712.8b: the faces of a modal double-faced card.
    if let (Some(back), Some(o)) = (&info.back_face, state.object(id)) {
        info.labels.faces = Some(tr!("cast-choose-face"));
        info.labels.front = Some(super::name_and_cost(
            &o.card.name,
            &o.card
                .mana_cost
                .as_ref()
                .map(|c| c.to_string())
                .unwrap_or_default(),
        ));
        info.labels.back = Some(super::name_and_cost(&back.name, &back.mana_cost));
    }
    // Rule 601.3 (Muldrotha): the permanent type it's cast as.
    let types = permanent_type_choices(state, id);
    if !types.is_empty() {
        info.labels.permanent_types = Some(tr!("cast-choose-permanent-type"));
        info.permanent_types = types
            .into_iter()
            .map(|card_type| PermanentTypeChoice {
                card_type,
                label: tr!(
                    "cast-as-permanent-type",
                    kind = super::describe::card_type_name(card_type, 1)
                ),
            })
            .collect();
    }
    // Rules 702.160a / 719.3: a prototype card may be cast prototyped.
    if let Some(probe) = as_prototyped(state, id)
        && let Some(prototyped) = cast_info_of(&probe, id, hand)
    {
        let card = &probe.object(id).expect("probed").card;
        info.prototype = Some(PrototypeInfo {
            cost: card
                .mana_cost
                .as_ref()
                .map(|c| c.to_string())
                .unwrap_or_default(),
            power: card.power.unwrap_or(0),
            toughness: card.toughness.unwrap_or(0),
            castable: castable(state, id, Way::Prototyped).is_some(),
            info: Box::new(prototyped),
            label: tr!(
                "cast-prototyped",
                cost = card
                    .mana_cost
                    .as_ref()
                    .map(|c| c.to_string())
                    .unwrap_or_default(),
                power = card.power.unwrap_or(0),
                toughness = card.toughness.unwrap_or(0)
            ),
        });
    }
    if info.adventure.is_some() || info.prototype.is_some() {
        info.normally = Some(castable(state, id, Way::Normal).is_some());
    }
    Ok(info)
}

/// How many modes a spell being cast chooses (`modes_to_choose`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ModesToChoose {
    /// The fewest.
    pub min: u32,
    /// The most.
    pub max: u32,
    /// The words that ask for them ("Choose 1 to 3").
    pub prompt: String,
}

/// Rule 700.2d: how many modes the modal spell `action` casts chooses, with
/// the X, additional and optional costs it names so far; its modes and
/// targets may still be missing. "Choose one. If [condition], choose [N]
/// instead" (`CastInfo::more_modes`) is settled: the condition holds or not.
/// `None` for anything else, "choose X" and "choose up to N {P} worth of
/// modes" among them.
pub fn modes_to_choose(state: &GameState, action: &GameAction) -> Option<ModesToChoose> {
    let GameAction::CastSpell {
        player,
        card: crate::action::CardToPlay::Object(id),
        x,
        payment,
        back_face,
        adventure,
        half,
        ..
    } = action
    else {
        return None;
    };
    let proposed = match half {
        _ if *back_face => back_face_up(state, *id).ok(),
        _ if *adventure => as_adventure(state, *id),
        Some(half) => as_half(state, *id, *half),
        None => None,
    };
    let state = proposed.as_ref().unwrap_or(state);
    let spell = state.object(*id)?.card.spell_ability()?;
    if spell.choose_x || spell.pawprint_budget.is_some() {
        return None;
    }
    let (min, max) = crate::engine::casting::mode_span(state, *id, *player, *x, payment)?;
    let several = max > 1 || min != max;
    let prompt = if several {
        tr!("modes-choose", count = modes_span(min, max))
    } else {
        tr!("modes-choose-one")
    };
    Some(ModesToChoose {
        min,
        max,
        prompt: if spell.same_mode_repeatable {
            tr!("modes-repeatable", prompt = prompt)
        } else {
            prompt
        },
    })
}

/// A number of modes, or from one number to another.
fn modes_span(min: u32, max: u32) -> String {
    if max > min {
        tr!("modes-span", min = min, max = max)
    } else {
        max.to_string()
    }
}

/// `state` with `id` showing its prototyped characteristics, as it has
/// them while it's cast prototyped (rules 719.3a-b), for asking what
/// casting it that way takes; `None` if it has no prototype.
fn as_prototyped(state: &GameState, id: ObjectId) -> Option<GameState> {
    let mut probe = state.clone();
    crate::mechanics::prototype::begin_casting(&mut probe, id).ok()?;
    Some(probe)
}

/// The parts of a cost that aren't mana.
fn beyond_mana(costs: &[Cost]) -> Vec<Cost> {
    costs
        .iter()
        .filter(|c| !matches!(c, Cost::Mana(_)))
        .cloned()
        .collect()
}

fn cast_info_of(state: &GameState, id: ObjectId, hand: HandAbilities) -> Option<CastInfo> {
    let obj = state.object(id)?;
    let player = caster(state, id);
    let card = &obj.card;
    let as_cast = state.abilities_as_cast(id, player);
    // Rule 702.153b: each instance of casualty is paid on its own.
    let casualties = as_cast
        .iter()
        .filter(|a| matches!(a, Ability::Casualty(_) | Ability::CasualtyX { .. }))
        .count();
    let casualty_x = as_cast
        .iter()
        .any(|a| matches!(a, Ability::CasualtyX { .. }));
    let mut info = CastInfo {
        has_x: card.chooses_x() || casualty_x,
        casualty_x,
        x_life: card
            .abilities
            .iter()
            .any(|a| matches!(a, Ability::AdditionalCost(Cost::PayXLife))),
        casualty: as_cast
            .iter()
            .filter_map(|a| match a {
                Ability::Casualty(n) => Some(*n),
                _ => None,
            })
            .min(),
        modes: card.spell_ability().map_or(0, |s| s.modes.len()),
        mode_labels: card
            .spell_ability()
            .filter(|s| !s.modes.is_empty())
            .map(|s| super::abilities::mode_labels(state, id, None, &s.modes))
            .unwrap_or_default(),
        modes_chosen_by_opponent: card
            .spell_ability()
            .is_some_and(|s| s.modes_chosen_by_opponent),
        kicker: None,
        kickers: vec![],
        kicker_costs: vec![],
        multikicker: false,
        // Rule 702.175b: printed ones first, then granted ones (610.5).
        offspring: as_cast
            .iter()
            .filter_map(|a| match a {
                Ability::Offspring(c) => Some(c.to_string()),
                _ => None,
            })
            .collect(),
        // Rules 702.56a-b: as cast, granted replicate included.
        replicate: crate::mechanics::replicate::instances(&as_cast)
            .iter()
            .map(|c| c.words(card))
            .collect(),
        replicate_costs: replicate_choices(state, player, id, &as_cast),
        repeatable: vec![],
        repeatable_costs: vec![],
        buyback: None,
        buyback_costs: vec![],
        flashback: None,
        alternative: None,
        alternative_mana_from: None,
        mana_from: None,
        flash_surcharge: None,
        own_flash: crate::engine::casting::may_choose_own_flash(state, player, id, card),
        life_for_reduction: crate::engine::casting::life_for_reduction_offers(
            state, card, id, player,
        )
        .into_iter()
        .map(|(source, life, mana)| LifeForReduction {
            source,
            life,
            reduces: mana.to_string(),
            label: tr!(
                "cast-life-for-reduction",
                life = life,
                source = super::object_name(state, source),
                mana = mana.to_string()
            ),
        })
        .collect(),
        mana_for_counters: crate::engine::casting::mana_for_counters_offers(
            state, card, id, player,
        )
        .into_iter()
        .map(|(source, counter)| ManaForCounters {
            source,
            label: tr!(
                "cast-mana-for-counters",
                source = super::object_name(state, source),
                counter = super::describe::counter_name(&counter)
            ),
        })
        .collect(),
        phyrexian: life_symbols(state, player, card).len() as u32,
        plot: None,
        plots: vec![],
        plotted: obj.zone == Zone::Exile && obj.plotted_turn.is_some(),
        suspend: None,
        suspend_count: None,
        costs: vec![],
        choose: card.spell_ability().map_or(1, |s| s.choose.max(1)),
        choose_x: card.spell_ability().is_some_and(|s| s.choose_x),
        same_mode_repeatable: card.spell_ability().is_some_and(|s| s.same_mode_repeatable),
        choose_min: card.spell_ability().and_then(|s| s.choose_min),
        mode_costs: card
            .spell_ability()
            .map(|s| {
                s.modes
                    .iter()
                    .map(|m| m.cost.as_ref().map(|c| c.to_string()))
                    .collect()
            })
            .unwrap_or_default(),
        pawprint_budget: card.spell_ability().and_then(|s| s.pawprint_budget),
        pawprints: card
            .spell_ability()
            .map(|s| s.modes.iter().map(|m| m.pawprints).collect())
            .unwrap_or_default(),
        more_modes: card.more_modes().map(|(_, _, n)| n),
        more_modes_min: card
            .more_modes()
            .filter(|(_, min, max)| min < max)
            .map(|(_, min, _)| min),
        hand_abilities: vec![],
        back_face: card
            .double_faced
            .as_ref()
            .filter(|d| !d.back && card.is_modal_double_faced())
            .map(|d| FaceInfo {
                name: d.other_face.name.clone(),
                mana_cost: d
                    .other_face
                    .mana_cost
                    .as_ref()
                    .map(|c| c.to_string())
                    .unwrap_or_default(),
            }),
        adventure: None,
        halves: vec![],
        fused: None,
        permanent_types: vec![],
        permissions: vec![],
        prototype: None,
        normally: None,
        teamwork: crate::mechanics::teamwork::power_needed(&as_cast),
        more_modes_with_teamwork: card
            .more_modes()
            .is_some_and(|(c, _, _)| *c == Condition::CastUsingTeamwork),
        keyword_costs: keyword_cost_options(state, id),
        escalate: crate::mechanics::escalate::escalate_costs(&card.abilities).map(|costs| {
            let rest: Vec<Cost> = costs
                .iter()
                .filter(|c| !matches!(c, Cost::Mana(_)))
                .cloned()
                .collect();
            let cost = costs_list(costs);
            EscalateInfo {
                costs: cost_choices(state, player, id, &rest),
                label: tr!("cast-escalate", costs = cost.clone()),
                cost,
            }
        }),
        x_colors: card
            .abilities
            .iter()
            .find_map(|a| match a {
                Ability::SpendOnlyColorOnX(mana) => Some(mana.colors()),
                _ => None,
            })
            .filter(|colors| colors.len() > 1)
            .unwrap_or_default(),
        entwine: crate::mechanics::entwine::entwine_costs(&card.abilities).map(|costs| {
            let cost = super::describe::costs_list(costs);
            EntwineInfo {
                costs: cost_choices(state, player, id, &beyond_mana(costs)),
                label: tr!("cast-entwine", costs = cost.clone()),
                cost,
            }
        }),
        splice: crate::mechanics::splice::candidates(state, player, id)
            .into_iter()
            .map(|(spliced, costs)| {
                let cost = super::describe::costs_list(&costs);
                SpliceOption {
                    card: spliced,
                    costs: cost_choices(state, player, id, &beyond_mana(&costs)),
                    label: tr!(
                        "cast-splice",
                        card = super::object_name(state, spliced),
                        costs = cost.clone()
                    ),
                    cost,
                }
            })
            .collect(),
        foretell: None,
        foretell_action: None,
        optional_cost: None,
        gift: as_cast.iter().find_map(|a| match a {
            // Rule 702.174a: the card's keyword line ("Gift a Food").
            Ability::Gift { gift, .. } => Some(i18n::card_text(&format!("Gift {}", gift.name()))),
            _ => None,
        }),
        assist: as_cast.contains(&Ability::assist()),
        life_or_pay: card.abilities.iter().find_map(|a| match a {
            Ability::AdditionalCost(Cost::LifeOrPay { life, mana }) => {
                Some((*life, mana.to_string()))
            }
            _ => None,
        }),
        labels: CastLabels::default(),
    };
    // Rules 118.9 / 610.5: the printed-style alternative cost it has as
    // it's cast, granted ones too ("Dinosaur spells you cast have prowl
    // {2}{R}"). With parts that aren't mana, it's one of the
    // `keyword_costs`, which ask for them (`keyword_cost_options`).
    if let Some((cost, mana_from)) = as_cast.iter().find_map(|a| match a {
        Ability::AlternativeCost {
            cost,
            spend_only_mana_from,
            additional,
            condition,
        } if additional.is_empty()
            && condition.as_ref().is_none_or(|c| {
                crate::engine::resolve::condition_holds(state, c, player, Some(id), false)
            }) =>
        {
            Some((cost, spend_only_mana_from))
        }
        _ => None,
    }) {
        info.alternative = Some(cost.to_string());
        info.alternative_mana_from = mana_from.as_ref().map(describe_filter_plural);
    }
    let mut additional = vec![];
    let flashbacks = crate::mechanics::flashback::instances(&state.ability_list(id), card).len();
    for a in &card.abilities {
        match a {
            Ability::Kicker(c) => {
                if info.kicker.is_none() {
                    info.kicker = Some(c.to_string());
                }
                info.kickers.push(c.to_string());
                info.kicker_costs.push(vec![]);
            }
            // Rule 702.33c: paid any number of times.
            Ability::Multikicker(c) => {
                if info.kicker.is_none() {
                    info.kicker = Some(c.to_string());
                }
                info.kickers.push(c.to_string());
                info.kicker_costs.push(vec![]);
                info.multikicker = true;
            }
            // Rule 702.33a: "Kicker—[costs]", and choices for what isn't mana.
            Ability::KickerCost(costs) => {
                let choices = cost_choices(state, player, id, costs);
                let text = costs_list(costs);
                if info.kicker.is_none() {
                    info.kicker = Some(text.clone());
                }
                info.kickers.push(text);
                info.kicker_costs.push(choices);
            }
            // Listed from the abilities as cast below (702.56a, 702.175b:
            // granted ones too).
            Ability::Offspring(_) | Ability::Replicate(_) => {}
            Ability::RepeatableAdditionalCost(c) => info.repeatable.push(c.to_string()),
            // Rule 702.157a: another one.
            Ability::Squad(costs) => {
                let choices = cost_choices(state, player, id, costs);
                if !choices.is_empty() {
                    info.repeatable_costs
                        .resize(info.repeatable.len() + 1, vec![]);
                    info.repeatable_costs[info.repeatable.len()] = choices;
                }
                info.repeatable.push(costs_list(costs));
            }
            // Rule 702.27a: likewise.
            Ability::Buyback(costs) => {
                let costs = crate::mechanics::buyback::reduced(state, costs);
                info.buyback = Some(costs_list(&costs));
                info.buyback_costs = cost_choices(state, player, id, &costs);
            }
            // Listed above, from the abilities it has as it's cast (granted
            // ones too).
            Ability::AlternativeCost { .. } => {}
            Ability::FlashIfPaying(c) => info.flash_surcharge = Some(c.to_string()),
            // "You can't spend mana to cast this spell": only its label says so.
            Ability::SpendOnlyManaFrom(f) if f.is_nothing() => {}
            Ability::SpendOnlyManaFrom(f) => info.mana_from = Some(describe_filter_plural(f)),
            Ability::AdditionalCost(c) => additional.push(c.clone()),
            // Rule 702.34a: the rest of a flashback cost, for a card in the
            // graveyard (cast from there with flashback); of several, each
            // one's is offered with it (118.9a).
            Ability::FlashbackAdditionalCost(c)
                if matches!(obj.zone, Zone::Graveyard(_)) && flashbacks == 1 =>
            {
                additional.push(c.clone())
            }
            // Every other ability is listed (no `_` arm), so a new one fails
            // to compile here until someone decides whether casting the card
            // asks the client something for it.
            // Only from the graveyard (above).
            Ability::FlashbackAdditionalCost(_) => {}
            // Listed below, from the abilities it has now (granted ones
            // too).
            Ability::CastFromGraveyardWithCosts(_) => {}
            // Rule 702.143a: offered below, from the abilities it has now
            // (granted ones too, 702.143d), as foretelling reads them.
            Ability::Foretell(_) => {}
            // Rule 702.62a: suspended from hand (`suspend`, below), not
            // cast.
            Ability::Suspend(_) => {}
            // Offered below or by `keyword_cost_options`, from the
            // abilities as cast (610.5: granted ones too): flashback, plot,
            // warp, mayhem, harmonize, the keywords' alternative costs
            // (`alternative_route`), casualty, conspire, teamwork, gift,
            // the optional additional cost, and the hand abilities
            // (cycling, ninjutsu).
            Ability::Flashback(_)
            | Ability::Plot(_)
            | Ability::Disturb(_)
            | Ability::MoreThanMeetsTheEye(_)
            | Ability::Cleave { .. }
            | Ability::Overload { .. }
            | Ability::Warp { .. }
            | Ability::Blitz { .. }
            | Ability::Dash(_)
            | Ability::Freerunning { .. }
            | Ability::Mayhem(_)
            | Ability::Harmonize(_)
            | Ability::Emerge { .. }
            | Ability::Escalate(_)
            | Ability::Entwine(_)
            // Rule 702.47a: a cost of the spell it's spliced onto
            // (`CastInfo::splice`), and text only a spell has.
            | Ability::Splice { .. }
            | Ability::Spliced { .. }
            // Rule 702.48a: offered below.
            | Ability::Offering(_)
            | Ability::BeamMeUp { .. }
            | Ability::Companion(_)
            | Ability::Escape { .. }
            | Ability::Sneak(_)
            | Ability::WebSlinging(_)
            | Ability::Evoke(_)
            | Ability::Impending { .. }
            | Ability::Bestow { .. }
            | Ability::Mutate(_)
            | Ability::Morph { .. }
            | Ability::Disguise(_)
            | Ability::DisguiseCostsLess { .. }
            | Ability::Casualty(_)
            | Ability::CasualtyX { .. }
            | Ability::Conspire
            | Ability::Teamwork(_)
            | Ability::Gift { .. }
            | Ability::OptionalAdditionalCost(_)
            | Ability::Cycling { .. }
            | Ability::Ninjutsu(_)
            | Ability::CommanderNinjutsu(_) => {}
            // Keywords: convoke, delve and improvise are offered below
            // (`Keyword::*`); the rest ask nothing as it's cast.
            Ability::Keyword(_) => {}
            // Cost changes and permissions the engine applies itself (rules
            // 601.2f, 702.41a affinity, 601.3): nothing to choose.
            Ability::Affinity(_)
            | Ability::CostsLess { .. }
            | Ability::CostsLessBy(_)
            | Ability::CostsMoreBy(_)
            | Ability::CostsLessMana { .. }
            | Ability::CostsMoreMana { .. }
            | Ability::SpendOnlyColorOnX(_)
            | Ability::CastFromGraveyardIf(_)
            | Ability::MayCastThisFrom(_)
            | Ability::CastFromGraveyardUsing(_)
            | Ability::FlashIf(_)
            | Ability::CastOnly(_) => {}
            // Rule 702.94a: miracle is offered by its trigger's decision.
            // Rule 702.35a: madness is offered by its trigger's decision.
            Ability::Miracle(_) | Ability::Madness(_) | Ability::MadnessAdditionalCost(_) => {}
            // Not about casting it: the spell's own effect (modes, X and
            // targets are above and in `target_options`), and abilities that
            // work once it's a permanent or from other zones.
            Ability::Spell(_)
            | Ability::Activated(_)
            | Ability::Triggered(_)
            | Ability::Static(_)
            | Ability::Enchant(_)
            | Ability::EnchantPlayer(_)
            | Ability::Equip(_)
            | Ability::EquipQuality { .. }
            | Ability::EquipPlaneswalker(_)
            | Ability::EquipCostsLess { .. }
            | Ability::EquipWith(_)
            | Ability::HexproofFrom(_)
            | Ability::HexproofFromAbilities
            | Ability::ProtectionFrom(_)
            | Ability::ProtectionKeepingAuras { .. }
            | Ability::ProtectionKeepingAttached { .. }
            | Ability::Station
            | Ability::Reconfigure { .. }
            | Ability::Embalm(_)
            | Ability::Eternalize { .. }
            | Ability::Encore(_)
            | Ability::Unearth(_)
            | Ability::UnearthWith(_)
            | Ability::Scavenge(_)
            | Ability::Craft(_)
            | Ability::Toxic(_)
            | Ability::Landwalk(_)
            | Ability::BandsWithOther(_) => {}
        }
    }
    // Rule 702.133a: jump-start (granted too, 613.1f), for a card in its
    // owner's graveyard: cast from there with a discard in addition.
    if crate::mechanics::jump_start::casts_from_graveyard(state, id) {
        additional.push(Cost::DiscardCard);
    }
    // Rule 601.3: "cast this from your graveyard by [costs]".
    if matches!(obj.zone, Zone::Graveyard(_)) {
        additional.extend(graveyard_casting_costs(state, id));
    }
    // Rules 702.170a / 702.170f: plot, printed or granted (613.1f), from
    // the hand or where a static ability lets it work.
    info.plots = crate::mechanics::plot::plot_costs(state, obj.owner, id)
        .into_iter()
        .map(|c| c.map_or_else(|| UNPAYABLE.to_string(), |c| c.to_string()))
        .collect();
    info.plot = info.plots.first().cloned();
    // Rules 702.62a / 702.62c: suspended from hand when it could be cast.
    if let Some(c) = crate::mechanics::suspend::suspend_offer(state, obj.owner, id) {
        info.suspend = Some(c.cost.to_string());
        info.suspend_count = c.count;
    }
    // Flashback, printed or granted (613.1f), with "equal to its mana
    // cost" resolved; several are offered by `keyword_cost_options`.
    if flashbacks == 1 {
        for a in &state.ability_list(id) {
            if let Ability::Flashback(c) = a {
                info.flashback = c.for_card(card).map(|c| c.to_string());
            }
        }
    }
    // Rules 702.185a / 702.152a: the rest of a warp or blitz cost cast from
    // where that keyword is required (the graveyard).
    for alt in [AlternativeCost::Warp, AlternativeCost::Blitz] {
        if info
            .keyword_costs
            .iter()
            .any(|k| k.required && k.alternative == alt)
            && let Some(rest) = keyword_cost_rest(state, id, alt, None)
        {
            additional.extend(rest);
        }
    }
    // Rules 118.9b / 701.67a: a permission that requires waterbending {X},
    // X its mana value, rather than paying its mana cost.
    if waterbend_required(state, id) {
        additional.push(Cost::Waterbend(
            crate::mechanics::waterbend::mana_value_cost(card),
        ));
    }
    additional.extend(crate::engine::casting::costs_added_to_casting(
        state, card, player, id,
    ));
    info.costs = cost_choices(state, player, id, &additional);
    // Rule 118.8b: "As an additional cost to cast this spell, you may ...":
    // every part, paid together ("choose a creature type and behold two
    // creatures of that type").
    let optional: Vec<Cost> = card
        .abilities
        .iter()
        .filter_map(|a| match a {
            Ability::OptionalAdditionalCost(c) => Some(c.clone()),
            _ => None,
        })
        .collect();
    if !optional.is_empty() {
        let costs = cost_choices(state, player, id, &optional);
        info.optional_cost = Some(OptionalCostInfo {
            // Its parts' choices, or (none naming objects: "pay 2 life")
            // its costs in words.
            description: and_list(&if costs.is_empty() {
                optional
                    .iter()
                    .map(|c| {
                        uncapitalized(&match c {
                            Cost::Mana(m) => tr!("cost-pay-mana", mana = m.to_string()),
                            c => describe_cost(c),
                        })
                    })
                    .collect::<Vec<_>>()
            } else {
                costs.iter().map(|c| c.description.clone()).collect()
            }),
            costs,
        });
    }
    // Rules 702.143a / 702.143d: foretold from its owner's hand during
    // their turn, its foretell cost its own or granted (613.1f), as
    // foretelling decides it.
    if let Ok((cost, action)) = crate::mechanics::foretell::may_foretell(state, obj.owner, id) {
        // Rule 118.6: a foretell cost based on a missing mana cost is
        // unpayable; foretelling it is still allowed.
        info.foretell = Some(
            cost.for_card(&obj.card)
                .map_or_else(String::new, |c| c.to_string()),
        );
        info.foretell_action = Some(action.to_string());
    }
    // Rule 118.9: keywords' alternative costs (`alternative_route`: sneak
    // 702.190a, web-slinging 702.188a, evoke 702.74a, impending 702.176a,
    // morph 702.37c, disguise 702.168b), wherever the card may be cast
    // (601.3: from the hand, from exile or a graveyard an effect lets it be
    // cast from, or from a graveyard "using" the keyword; those it may not
    // be cast for from here are left out below). Required where only that
    // keyword lets it be cast from where it is.
    let required = |alternative| only_way_from_here(state, id, alternative);
    for (alternative, instance, cost, other) in crate::mechanics::keyword_alternatives(&as_cast) {
        let candidates = crate::mechanics::return_candidates(state, player, alternative);
        let (keyword, returned) = match alternative_route(alternative) {
            AlternativeRoute::KeywordReturn { keyword, returned } => (keyword, returned),
            // Only mana (impending 702.176a, face down for morph 702.37c and
            // disguise 702.168b), or mana and the rest of an evoke cost
            // (702.74a).
            AlternativeRoute::KeywordMana {
                keyword,
                note,
                face_down,
            } => {
                let mut option = KeywordCostOption::new(
                    alternative,
                    i18n::message(keyword, &[]),
                    KeywordCostWords {
                        cost: mana_and_other(&cost, &other),
                        note: Some(i18n::message(note, &[])),
                        face_down: face_down.map(|f| i18n::message(f, &[])),
                    },
                    required(alternative),
                );
                option.costs = cost_choices(state, player, id, &other);
                option.instance = instance;
                info.keyword_costs.push(option);
                continue;
            }
            // Not a keyword's: offered by `keyword_cost_options` and the
            // other `CastInfo` fields.
            AlternativeRoute::WithItsCosts
            | AlternativeRoute::Harmonize
            | AlternativeRoute::Emerge
            | AlternativeRoute::BeamMeUp
            | AlternativeRoute::Freerunning
            | AlternativeRoute::Transformed
            | AlternativeRoute::TextChanged
            | AlternativeRoute::Bestow
            | AlternativeRoute::Mutate
            | AlternativeRoute::Allowed
            | AlternativeRoute::AsAnEffectResolves => continue,
        };
        // Only when something can be returned.
        if candidates.is_empty() {
            continue;
        }
        let description = tr!("cast-return-to-hand", what = i18n::message(returned, &[]));
        let mut option = KeywordCostOption::new(
            alternative,
            i18n::message(keyword, &[]),
            KeywordCostWords::cost(comma_list(vec![cost.to_string(), description.clone()])),
            required(alternative),
        );
        option.costs = vec![
            CostChoice::new(CostChoiceKind::Return, description)
                .count(1)
                .candidates(candidates),
        ];
        option.instance = instance;
        info.keyword_costs.push(option);
    }
    // Rule 118.9: alternative costs static abilities of permanents its
    // caster controls allow ("you may pay {W}{U}{B}{R}{G} rather than pay
    // the mana cost for spells you cast"), each named by its instance.
    // Their parts that aren't mana ("collect evidence 10", rule 118.9) are
    // asked for with them.
    for (i, allowed) in state
        .spell_alternative_costs(player, id)
        .into_iter()
        .enumerate()
    {
        let AllowedCost {
            by: source,
            mana: cost,
            other,
            ..
        } = allowed;
        let costs = cost_choices(state, player, id, &other);
        let mana = (other.is_empty() || cost.mana_value() > 0).then(|| cost.to_string());
        let cost = comma_list(mana.into_iter().chain(describe_costs(&other)).collect());
        let mut option = KeywordCostOption::new(
            AlternativeCost::Allowed,
            source.and_then(|id| state.characteristics(id)).map_or_else(
                || tr!("cast-keyword-alternative-cost"),
                |c| i18n::card_name(&c.name),
            ),
            KeywordCostWords::cost(cost),
            false,
        );
        option.costs = costs;
        option.instance = Some(i);
        info.keyword_costs.push(option);
    }
    // Rule 702.153a: casualty N: may sacrifice a creature you control with
    // power N or greater (702.153b: one for each instance).
    if let Some(n) = info.casualty {
        info.costs.push(
            CostChoice::new(CostChoiceKind::Casualty, tr!("cast-casualty", count = n))
                .count(casualties)
                .power(n)
                .optional(true)
                .candidates(
                    state
                        .permanents_controlled_by(player)
                        .into_iter()
                        .filter(|c| {
                            *c != id
                                && state.is_creature(*c)
                                && state.power(*c).is_some_and(|p| p >= n as i32)
                        })
                        .collect(),
                ),
        );
    }
    // Rules 702.153a / 107.3a: casualty X: any creature you control, X up
    // to its power.
    if casualty_x && info.casualty.is_none() {
        let candidates: Vec<ObjectId> = state
            .permanents_controlled_by(player)
            .into_iter()
            .filter(|c| *c != id && state.is_creature(*c))
            .collect();
        let mut choice = CostChoice::new(CostChoiceKind::Casualty, tr!("cast-casualty-x"))
            .count(casualties)
            .optional(true);
        choice.values = candidates
            .iter()
            .map(|c| state.power(*c).unwrap_or(0))
            .collect();
        info.costs.push(choice.candidates(candidates));
    }
    // Rule 702.48a: offering: a permanent of its quality to sacrifice.
    if as_cast.iter().any(|a| matches!(a, Ability::Offering(_))) {
        info.costs.push(
            CostChoice::new(CostChoiceKind::Offering, tr!("cast-offering"))
                .optional(true)
                .candidates(crate::mechanics::offering::sacrifice_candidates(
                    state, player, &as_cast,
                )),
        );
    }
    // Rule 702.78a: conspire: two untapped creatures sharing a color with it
    // (702.78b: this asks for one instance).
    if as_cast.iter().any(|a| matches!(a, Ability::Conspire)) {
        let colors = state
            .characteristics_arc(id)
            .map(|c| c.colors.clone())
            .unwrap_or_default();
        info.costs.push(
            CostChoice::new(CostChoiceKind::Conspire, tr!("cast-conspire"))
                .count(2)
                .optional(true)
                .candidates(
                    state
                        .permanents_controlled_by(player)
                        .into_iter()
                        .filter(|c| {
                            crate::mechanics::conspire::can_conspire(state, player, &colors, *c)
                        })
                        .collect(),
                ),
        );
    }
    let untapped_creatures = || -> Vec<ObjectId> {
        state
            .permanents_controlled_by(player)
            .into_iter()
            .filter(|c| state.is_creature(*c) && state.object(*c).is_some_and(|o| !o.tapped))
            .collect()
    };
    // Rule 702.194a: teamwork N: may tap creatures with total power N.
    if let Some(n) = info.teamwork {
        info.costs.push(
            CostChoice::new(CostChoiceKind::Teamwork, tr!("cast-teamwork", count = n))
                .power(n)
                .optional(true)
                .candidates(untapped_creatures()),
        );
    }
    // Rule 702.126a: untapped artifacts you control may help pay (610.5:
    // improvise granted to the spell as it's cast counts).
    if as_cast.contains(&Ability::Keyword(Keyword::Improvise)) {
        info.costs.push(
            CostChoice::new(CostChoiceKind::Improvise, tr!("cast-improvise"))
                .optional(true)
                .candidates(
                    state
                        .permanents_controlled_by(player)
                        .into_iter()
                        .filter(|c| {
                            state
                                .characteristics_arc(*c)
                                .is_some_and(|ch| ch.has_type(crate::card::CardType::Artifact))
                                && state.object(*c).is_some_and(|o| !o.tapped)
                        })
                        .collect(),
                ),
        );
    }
    // Rule 702.51a: untapped creatures you control may help pay (610.5:
    // convoke granted to the spell as it's cast counts).
    if as_cast.contains(&Ability::Keyword(Keyword::Convoke)) {
        info.costs.push(
            CostChoice::new(CostChoiceKind::Convoke, tr!("cast-convoke"))
                .optional(true)
                .candidates(untapped_creatures()),
        );
    }
    // Rule 702.66a: cards in your graveyard may pay generic mana (610.5:
    // delve granted to the spell as it's cast counts).
    if as_cast.contains(&Ability::Keyword(Keyword::Delve)) {
        info.costs.push(
            CostChoice::new(CostChoiceKind::Delve, tr!("cast-delve"))
                .optional(true)
                .candidates(
                    state
                        .player(player)
                        .graveyard
                        .iter()
                        .copied()
                        .filter(|c| *c != id)
                        .collect(),
                ),
        );
    }
    if hand == HandAbilities::Listed && obj.zone == Zone::Hand(obj.owner) {
        // Abilities that function only from the hand (cycling 702.29a,
        // ninjutsu 702.49a, a cost or effect moving the card out of it
        // 113.6j), as the engine activates them (keywords through
        // `mechanics::activated_form`).
        for (index, a) in state.ability_list(id).iter().enumerate() {
            let Some(x) = activated_form_of(state, id, Some(a)) else {
                continue;
            };
            if !(crate::mechanics::functions_only_from_hand(a) || x.functions_only_from_hand()) {
                continue;
            }
            let text = x
                .text
                .as_deref()
                .map_or_else(|| describe_ability(a), i18n::card_text);
            info.hand_abilities.push(HandAbility {
                index,
                label: super::abilities::without_reminder(&text),
                available: super::abilities::can_activate(state, player, id, index),
                text,
                targets: x.targets.len(),
                has_x: x
                    .costs
                    .iter()
                    .any(|c| matches!(c, Cost::Mana(m) if m.x_count() > 0)),
                costs: cost_choices(state, player, id, &x.costs),
            });
        }
    }
    // Rules 601.3 / 118.9: only the alternative costs it may be cast for
    // from where it is now (not emerge or dash from a graveyard nothing
    // lets it be cast from), as casting it judges the zone.
    info.keyword_costs.retain(|o| {
        crate::engine::casting::may_cast_from_its_zone(state, player, id, Some(o.alternative))
    });
    label_cast_options(&mut info, card, &life_symbols(state, player, card));
    // Every cost choice in words (those built here too).
    let label = |cs: &mut Vec<CostChoice>| {
        for c in cs.iter_mut() {
            *c = c.clone().labelled(state);
        }
    };
    label(&mut info.costs);
    info.kicker_costs.iter_mut().for_each(label);
    info.replicate_costs.iter_mut().for_each(label);
    info.repeatable_costs.iter_mut().for_each(label);
    if let Some(o) = &mut info.optional_cost {
        label(&mut o.costs);
    }
    for k in &mut info.keyword_costs {
        label(&mut k.costs);
    }
    for h in &mut info.hand_abilities {
        label(&mut h.costs);
    }
    Some(info)
}

/// `CastInfo::replicate_costs`: what one payment of each replicate cost
/// asks for besides mana; empty when none asks for anything.
fn replicate_choices(
    state: &GameState,
    player: PlayerId,
    id: ObjectId,
    abilities: &[Ability],
) -> Vec<Vec<CostChoice>> {
    let each: Vec<Vec<CostChoice>> = crate::mechanics::replicate::instances(abilities)
        .iter()
        .map(|c| cost_choices(state, player, id, &c.other_costs()))
        .collect();
    if each.iter().all(|c| c.is_empty()) {
        return vec![];
    }
    each
}

/// Fills `info.labels` and the mode labels' costs: the casting options of
/// `card` in words.
fn label_cast_options(info: &mut CastInfo, card: &CardDefinition, life_symbols: &[ManaSymbol]) {
    let l = &mut info.labels;
    // Rule 700.2h: a mode's additional cost, when its line doesn't show it.
    for (label, cost) in info.mode_labels.iter_mut().zip(&info.mode_costs) {
        if let Some(cost) = cost
            && !label.contains(cost.as_str())
        {
            *label = tr!("modes-with-cost", mode = label.clone(), cost = cost);
        }
    }
    if info.modes > 0 {
        let base = info.choose.max(1);
        let own = modes_span(info.choose_min.unwrap_or(base).min(base), base);
        let more_count = info
            .more_modes
            .map(|n| modes_span(info.more_modes_min.unwrap_or(n).min(n), n));
        let repeat = |prompt: String| {
            if info.same_mode_repeatable {
                tr!("modes-repeatable", prompt = prompt)
            } else {
                prompt
            }
        };
        let several = base > 1 || info.choose_min.is_some() || info.more_modes.is_some();
        l.modes = Some(if let Some(budget) = info.pawprint_budget {
            // Rule 700.2i.
            repeat(tr!(
                "modes-choose-pawprints",
                pawprints = "{P}".repeat(budget as usize)
            ))
        } else if info.choose_x {
            repeat(tr!("modes-choose", count = "X"))
        } else if several {
            repeat(match &more_count {
                Some(m) if !info.more_modes_with_teamwork => {
                    tr!("modes-choose-more", count = own, more = m)
                }
                _ => tr!("modes-choose", count = own),
            })
        } else {
            tr!("modes-choose-one")
        });
        if info.more_modes_with_teamwork
            && let Some(m) = &more_count
        {
            l.modes_with_teamwork = Some(repeat(tr!("modes-choose", count = m)));
        }
    }
    if let (Some(n), Some(more), true) = (
        info.teamwork,
        info.more_modes,
        info.more_modes_with_teamwork,
    ) {
        l.teamwork = Some(tr!("cast-teamwork-modes", count = n, modes = more));
    }
    if info.has_x {
        l.x = Some(if info.x_life {
            tr!("cast-choose-x-life")
        } else if info.casualty_x {
            // Rules 702.153a / 107.3a.
            tr!("cast-choose-x-casualty")
        } else {
            tr!("cast-choose-x")
        });
    }
    l.kickers = info
        .kickers
        .iter()
        .map(|k| {
            if info.multikicker {
                // Rule 702.33c.
                tr!("cast-multikicker", cost = k)
            } else {
                tr!("cast-kicker", cost = k)
            }
        })
        .collect();
    // Rules 118.9 / 601.2h: "spend only mana produced by Treasures to cast
    // it this way".
    l.alternative = info
        .alternative
        .as_ref()
        .map(|c| match &info.alternative_mana_from {
            Some(from) => tr!("cast-alternative-mana-from", cost = c, sources = from),
            None => tr!("cast-alternative", cost = c),
        });
    l.mana_from = info
        .mana_from
        .as_ref()
        .map(|from| tr!("cast-mana-from", sources = from))
        .or_else(|| {
            card.abilities
                .contains(&Ability::cant_spend_mana_to_cast())
                .then(|| tr!("cast-cant-spend-mana"))
        });
    l.life_or_pay = info
        .life_or_pay
        .as_ref()
        .map(|(life, mana)| tr!("cast-life-or-pay", life = *life, mana = mana));
    l.offspring = info
        .offspring
        .iter()
        .map(|c| tr!("cast-offspring", cost = c))
        .collect();
    l.replicate = info
        .replicate
        .iter()
        .map(|c| tr!("cast-replicate", cost = c))
        .collect();
    l.repeatable = info
        .repeatable
        .iter()
        .zip(card.abilities.iter().filter_map(|a| match a {
            Ability::RepeatableAdditionalCost(_) => Some(false),
            Ability::Squad(_) => Some(true),
            _ => None,
        }))
        .map(|(c, squad)| {
            if squad {
                tr!("cast-squad", cost = c)
            } else {
                tr!("cast-repeatable-cost", cost = c)
            }
        })
        .collect();
    l.buyback = info.buyback.as_ref().map(|c| tr!("cast-buyback", cost = c));
    l.assist = info.assist.then(|| tr!("cast-assist"));
    l.gift = info.gift.as_ref().map(|g| tr!("cast-gift", gift = g));
    l.optional_cost = info
        .optional_cost
        .as_ref()
        .map(|o| tr!("cast-optional-cost", cost = &o.description));
    l.flash_surcharge = info
        .flash_surcharge
        .as_ref()
        .map(|c| tr!("cast-flash-surcharge", cost = c));
    l.own_flash = info.own_flash.then(|| tr!("cast-own-flash"));
    l.flashback = info
        .flashback
        .as_ref()
        .map(|c| tr!("cast-flashback", cost = c));
    l.plotted = info.plotted.then(|| tr!("cast-plotted"));
    l.phyrexian = super::mana::life_label(life_symbols);
    if let Some(f) = &info.foretell {
        let action = info.foretell_action.clone().unwrap_or_else(|| "{2}".into());
        l.foretell = Some(tr!("cast-foretell", action = action.clone()));
        l.foretell_detail = Some(if f.is_empty() {
            tr!("cast-foretell-detail-unpayable", action = action)
        } else {
            tr!("cast-foretell-detail", action = action, cost = f)
        });
    }
    l.plots = info
        .plots
        .iter()
        .map(|p| {
            if p == UNPAYABLE {
                String::new()
            } else {
                tr!("cast-plot", cost = p)
            }
        })
        .collect();
    if !info.plots.is_empty() {
        l.plot_detail = Some(tr!("cast-plot-detail"));
    }
    if let Some(cost) = &info.suspend {
        let count = info
            .suspend_count
            .map_or("X".to_string(), |n| n.to_string());
        l.suspend = Some(tr!(
            "cast-suspend",
            count = count.clone(),
            cost = cost.clone()
        ));
        l.suspend_detail = Some(match info.suspend_count {
            Some(n) => tr!("cast-suspend-detail", count = n),
            None => tr!("cast-suspend-x-detail"),
        });
    }
}

/// How `CastInfo::plots` names a plot cost equal to a mana cost the card
/// doesn't have (rule 118.6): data, never shown (its label is empty).
const UNPAYABLE: &str = "unpayable";

/// The words of a keyword's alternative cost, for
/// [`KeywordCostOption::new`].
struct KeywordCostWords {
    /// The cost, as "{1}{R}" or "{B}, pay 2 life".
    cost: String,
    /// What it does or is, shown after the cost ("it's sacrificed when it
    /// enters").
    note: Option<String>,
    /// For a cost casting it face down (rules 702.37c / 702.168b): what
    /// it's cast as ("a 2/2 creature").
    face_down: Option<String>,
}

impl KeywordCostWords {
    /// Just the cost.
    fn cost(cost: String) -> KeywordCostWords {
        KeywordCostWords {
            cost,
            note: None,
            face_down: None,
        }
    }

    /// The cost and what it is.
    fn with_note(cost: String, note: String) -> KeywordCostWords {
        KeywordCostWords {
            cost,
            note: Some(note),
            face_down: None,
        }
    }
}

impl KeywordCostOption {
    /// A keyword's alternative cost named `keyword` (in words), asking for
    /// nothing more, with its label.
    fn new(
        alternative: AlternativeCost,
        keyword: String,
        words: KeywordCostWords,
        required: bool,
    ) -> KeywordCostOption {
        let cost = match &words.note {
            Some(note) => tr!("cast-cost-with-note", cost = &words.cost, note = note),
            None => words.cost.clone(),
        };
        let label = if required && alternative == AlternativeCost::Printed {
            tr!("cast-alternative-required", cost = &cost)
        } else if required {
            tr!(
                "cast-keyword-required",
                keyword = uncapitalized(&keyword),
                cost = &cost
            )
        } else if let Some(what) = &words.face_down {
            // Rules 702.37c / 702.168b: morph and disguise cast it face down.
            tr!(
                "cast-keyword-face-down",
                cost = &words.cost,
                keyword = uncapitalized(&keyword),
                what = what
            )
        } else {
            match &words.note {
                Some(note) => tr!(
                    "cast-keyword-instead-note",
                    keyword = &keyword,
                    cost = &words.cost,
                    note = note
                ),
                None => tr!(
                    "cast-keyword-instead",
                    keyword = &keyword,
                    cost = &words.cost
                ),
            }
        };
        KeywordCostOption {
            alternative,
            keyword,
            cost,
            required,
            costs: vec![],
            instance: None,
            label,
            face_down: matches!(
                alternative,
                AlternativeCost::Morph | AlternativeCost::Disguise
            ),
        }
    }
}

/// The mana an effect offers `card` for: each half's or face's own when it's
/// derived from what is cast (`OfferedCost::by_face`), "{3} or {W}".
pub(super) fn offered_mana(
    s: &GameState,
    card: ObjectId,
    cost: &crate::effect::OfferedCost,
) -> String {
    use crate::mechanics::miracle::{costs_by_face, in_words};
    match &cost.by_face {
        Some(by) => in_words(&costs_by_face(s, card, by)),
        None => cost.mana.to_string(),
    }
}

/// The parts of `id`'s warp, blitz, escape, bestow or printed alternative
/// cost that aren't mana (rules 702.185a, 702.152a, 702.138a, 702.103a,
/// 118.9: "Warp—{B}, Pay 2 life"), from its abilities as it's cast
/// (613.1f, 610.5). The `instance`-th of them, the first when unsaid (118.9a).
fn keyword_cost_rest(
    state: &GameState,
    id: ObjectId,
    alt: AlternativeCost,
    instance: Option<usize>,
) -> Option<Vec<Cost>> {
    state
        .abilities_as_cast(id, caster(state, id))
        .iter()
        .filter_map(|a| match (alt, a) {
            (AlternativeCost::Warp, Ability::Warp { additional, .. })
            | (AlternativeCost::Blitz, Ability::Blitz { additional, .. })
            | (AlternativeCost::Printed, Ability::AlternativeCost { additional, .. })
            | (AlternativeCost::Escape, Ability::Escape { additional, .. })
            | (AlternativeCost::Bestow, Ability::Bestow { additional, .. }) => Some(additional),
            _ => None,
        })
        .nth(instance.unwrap_or(0))
        .cloned()
}

/// The instances after the first of an alternative cost `player` may cast
/// `id` for that several of its abilities, or effects, give it (118.9a):
/// flashback (702.34a), escape (702.138a), foretell (702.143d).
fn later_instances(
    state: &GameState,
    id: ObjectId,
    card: &crate::card::CardDefinition,
    alt: AlternativeCost,
) -> std::ops::Range<usize> {
    let count = match alt {
        AlternativeCost::Flashback => {
            crate::mechanics::flashback::instances(&state.ability_list(id), card).len()
        }
        AlternativeCost::Escape => state
            .ability_list(id)
            .iter()
            .filter(|a| matches!(a, Ability::Escape { .. }))
            .count(),
        AlternativeCost::Foretell => crate::mechanics::foretell::costs(state, id, card).len(),
        _ => 1,
    };
    1..count.max(1)
}

/// An alternative cost in words: its mana ("{0}" only when it's nothing
/// else) and its other parts.
fn mana_and_other(mana: &ManaCost, other: &[Cost]) -> String {
    let shown = other.is_empty() || mana.mana_value() > 0 || mana.x_count() > 0;
    comma_list(
        shown
            .then(|| mana.to_string())
            .into_iter()
            .chain(describe_costs(other))
            .collect(),
    )
}

/// Rule 601.3: whether `alternative` is the only way `id` may be cast from
/// where it is now ("cast this card from your graveyard using its blitz
/// ability"): it may be cast from there for it, but not for its mana cost.
/// As casting it judges the zone.
pub(super) fn only_way_from_here(
    state: &GameState,
    id: ObjectId,
    alternative: AlternativeCost,
) -> bool {
    let by = caster(state, id);
    !crate::engine::casting::may_cast_from_its_zone(state, by, id, None)
        && crate::engine::casting::may_cast_from_its_zone(state, by, id, Some(alternative))
}

/// The keywords' alternative costs (rule 118.9) `id` may be cast for from
/// where it is now (`cast_info_of` leaves out those the engine refuses
/// there).
fn keyword_cost_options(state: &GameState, id: ObjectId) -> Vec<KeywordCostOption> {
    let Some(obj) = state.object(id) else {
        return vec![];
    };
    let (owner, player) = (obj.owner, caster(state, id));
    let abilities = state.ability_list(id);
    let mut out = vec![];
    let mut push = |alternative, keyword: String, words: KeywordCostWords, required| {
        out.push(KeywordCostOption::new(
            alternative,
            keyword,
            words,
            required,
        ))
    };
    let costs_text = |mana: &ManaCost, other: &[Cost]| {
        KeywordCostWords::cost(comma_list(
            std::iter::once(mana.to_string())
                .chain(describe_costs(other))
                .collect(),
        ))
    };
    let in_graveyard = obj.zone == Zone::Graveyard(owner);
    for a in &abilities {
        match a {
            // Rule 702.185a: from hand (optional), or from the graveyard
            // "using its warp ability".
            Ability::Warp { cost, additional } => {
                let from_graveyard = in_graveyard
                    && abilities.contains(&Ability::CastFromGraveyardUsing(AlternativeCost::Warp));
                if obj.zone == Zone::Hand(owner) || from_graveyard {
                    push(
                        AlternativeCost::Warp,
                        tr!("cast-keyword-warp"),
                        costs_text(cost, additional),
                        from_graveyard,
                    );
                }
            }
            // Below, with what the spell is given as it's cast.
            Ability::Blitz { .. } => {}
            // Rule 702.109a: wherever it may be cast.
            Ability::Dash(cost) => push(
                AlternativeCost::Dash,
                tr!("cast-keyword-dash"),
                costs_text(cost, &[]),
                only_way_from_here(state, id, AlternativeCost::Dash),
            ),
            // Rule 702.187b: discarded this turn.
            Ability::Mayhem(Some(cost)) => {
                let discards = crate::event::EventKind::Discarded;
                let discarded = state.history.this_turn.any(discards, |e| {
                    matches!(e, GameEvent::Discarded { player, card, .. } if *player == owner && *card == id)
                });
                if in_graveyard
                    && discarded
                    && let Some(mana) = cost.for_card(&obj.card)
                {
                    push(
                        AlternativeCost::Mayhem,
                        tr!("cast-keyword-mayhem"),
                        KeywordCostWords::cost(mana.to_string()),
                        true,
                    );
                }
            }
            // Only these three here (escape below); where every other
            // ability is offered is decided in `cast_info_of`'s exhaustive
            // match.
            _ => {}
        }
    }
    // Rule 702.138a: escape, from its owner's graveyard, printed or
    // granted (613.1f), each named by its instance (118.9a); the cards it
    // exiles are asked for with it. A land can't be cast (305.9).
    let escapes: Vec<(ManaCost, Vec<Cost>)> = abilities
        .iter()
        .filter_map(|a| match a {
            Ability::Escape { cost, additional } => Some((cost, additional)),
            _ => None,
        })
        .map(|(cost, additional)| (cost.for_card(&obj.card), additional.clone()))
        .filter_map(|(mana, additional)| mana.map(|m| (m, additional)))
        .collect();
    let mut escape_options = vec![];
    if in_graveyard && !obj.card.has_type(crate::card::CardType::Land) {
        let only = escapes.len() == 1;
        for (i, (mana, additional)) in escapes.iter().enumerate() {
            let mut option = KeywordCostOption::new(
                AlternativeCost::Escape,
                tr!("cast-keyword-escape"),
                costs_text(mana, additional),
                only,
            );
            option.costs = cost_choices(state, player, id, additional);
            option.instance = Some(i);
            escape_options.push(option);
        }
    }
    // Rule 702.34a: flashback, from its owner's graveyard, if it has several,
    // each named by its instance (118.9a); one alone is `CastInfo::flashback`.
    let flashbacks = crate::mechanics::flashback::instances(&abilities, &obj.card);
    let mut flashback_options = vec![];
    if in_graveyard && flashbacks.len() > 1 {
        for (i, (cost, other)) in flashbacks.iter().enumerate() {
            // Rule 118.6: "equal to its mana cost" with no mana cost.
            let Some(mana) = cost.for_card(&obj.card) else {
                continue;
            };
            let mut option = KeywordCostOption::new(
                AlternativeCost::Flashback,
                tr!("cast-keyword-flashback"),
                costs_text(&mana, other),
                only_way_from_here(state, id, AlternativeCost::Flashback),
            );
            option.costs = cost_choices(state, player, id, other);
            option.instance = Some(i);
            flashback_options.push(option);
        }
    }
    // Rule 118.9: an effect lets it be cast without paying its mana cost
    // (a static ability, "the next [...] spell you cast this turn").
    // The only way when nothing else lets it be cast from here (601.3).
    if state.may_cast_without_paying_mana_cost(player, id) {
        push(
            AlternativeCost::WithoutPayingManaCost,
            tr!("cast-keyword-free"),
            KeywordCostWords::cost(tr!("cast-without-paying")),
            only_way_from_here(state, id, AlternativeCost::WithoutPayingManaCost),
        );
    }
    // Rule 701.65a: an airbent card, for {2}.
    if obj.zone == Zone::Exile && obj.airbent {
        push(
            AlternativeCost::Airbend,
            tr!("cast-keyword-airbend"),
            KeywordCostWords::cost("{2}".into()),
            true,
        );
    }
    let mut foretell_options = vec![];
    // Rule 702.143a: a foretold card, after the turn it was foretold.
    if obj.zone == Zone::Exile && obj.foretold_turn.is_some_and(|t| t < state.turn.number) {
        // Rules 702.143d-e: each foretell cost it has.
        let costs = crate::mechanics::foretell::costs(state, id, &obj.card);
        let several = costs.len() > 1;
        for (i, cost) in costs.into_iter().enumerate() {
            let mut option = KeywordCostOption::new(
                AlternativeCost::Foretell,
                tr!("cast-keyword-foretell"),
                KeywordCostWords::cost(cost.to_string()),
                !several,
            );
            option.instance = several.then_some(i);
            foretell_options.push(option);
        }
    }
    // Rules 118.9b / 701.67a: a permission requiring waterbend {X}, X its
    // mana value (the permanents to tap are a `Waterbend` cost choice).
    if waterbend_required(state, id) {
        push(
            AlternativeCost::WaterbendManaValue,
            tr!("cast-keyword-waterbend"),
            KeywordCostWords::with_note(
                crate::mechanics::waterbend::mana_value_cost(&obj.card).to_string(),
                tr!("cast-note-mana-value"),
            ),
            true,
        );
    }
    // Rule 118.9b: a permission requiring life equal to its mana value (a
    // one-shot one, or a static one when no other lets it be cast from here).
    let mut permissions = state.permissions_to_play(player, id);
    let by_permission = permissions.next().is_some();
    if obj.zone != Zone::Hand(owner)
        && (state
            .permissions_to_play(player, id)
            .any(|p| p.life_for_mana_value)
            || (!by_permission && {
                // Required when every static permission letting it be cast
                // from here requires it.
                let statics = state.static_play_permissions(player, id);
                !statics.is_empty() && statics.iter().all(|p| p.life_for_mana_value)
            }))
    {
        push(
            AlternativeCost::LifeEqualToManaValue,
            tr!("cast-keyword-life"),
            KeywordCostWords::cost(tr!("cast-life-equal-to-mana-value")),
            true,
        );
    }
    // Rule 702.180a: harmonize, from its owner's graveyard, tapping up to
    // one untapped creature to reduce its generic mana by its power.
    let harmonize = abilities.iter().find_map(|a| match a {
        Ability::Harmonize(cost) if in_graveyard => cost.for_card(&obj.card),
        _ => None,
    });
    if let Some(mana) = harmonize {
        let mut option = KeywordCostOption::new(
            AlternativeCost::Harmonize,
            tr!("cast-keyword-harmonize"),
            KeywordCostWords::cost(mana.to_string()),
            true,
        );
        option.costs = vec![
            CostChoice::new(CostChoiceKind::Harmonize, tr!("cast-harmonize"))
                .count(1)
                .optional(true)
                .candidates(harmonize_candidates(state, player)),
        ];
        out.push(option);
    }
    // Rule 702.119a: emerge, sacrificing a creature to reduce its generic
    // mana by the creature's mana value; its own and those granted to the
    // spell as it's cast (610.5), each named by its instance (118.9a).
    let as_cast = state.abilities_as_cast(id, player);
    for (i, (cost, _)) in crate::mechanics::emerge::instances(&as_cast)
        .into_iter()
        .enumerate()
    {
        // Rule 118.6: none for a card with no mana cost.
        let Some(mana) = cost.for_card(&obj.card) else {
            continue;
        };
        let mut option = KeywordCostOption::new(
            AlternativeCost::Emerge,
            tr!("cast-keyword-emerge"),
            KeywordCostWords::cost(mana.to_string()),
            false,
        );
        option.costs = vec![
            CostChoice::new(CostChoiceKind::Emerge, tr!("cast-emerge"))
                .count(1)
                .candidates(crate::mechanics::emerge::sacrifice_candidates(
                    state, player, &as_cast, i,
                )),
        ];
        option.instance = Some(i);
        out.push(option);
    }
    // Rule 702.103a: bestow, cast as a bestowed Aura spell (its targets
    // from `target_options` with `bestowed`), the only way from the
    // graveyard "using its bestow ability" (601.3).
    if let Ok((mana, other)) = crate::mechanics::bestow::cost(&abilities) {
        let mut option = KeywordCostOption::new(
            AlternativeCost::Bestow,
            tr!("cast-keyword-bestow"),
            costs_text(&mana, &other),
            only_way_from_here(state, id, AlternativeCost::Bestow),
        );
        option.costs = cost_choices(state, player, id, &other);
        out.push(option);
    }
    // Rule 702.140a: mutate, its target from `target_options` with
    // `mutating`.
    if let Ok(mana) = crate::mechanics::mutate::cost(&abilities) {
        out.push(KeywordCostOption::new(
            AlternativeCost::Mutate,
            tr!("cast-keyword-mutate"),
            KeywordCostWords::cost(mana.to_string()),
            false,
        ));
    }
    // Rules 702.96a / 702.148a: overload and cleave, cast with the text
    // they change (cleave's targets from `target_options` with `cleaved`;
    // an overloaded spell has none, 702.96b).
    for (alternative, keyword) in [
        (AlternativeCost::Overload, tr!("cast-keyword-overload")),
        (AlternativeCost::Cleave, tr!("cast-keyword-cleave")),
    ] {
        if let Some((mana, _)) = obj.card.text_changed_version(alternative) {
            out.push(KeywordCostOption::new(
                alternative,
                keyword,
                KeywordCostWords::cost(mana.to_string()),
                false,
            ));
        }
    }
    // Rule 702.146a: disturb, cast transformed from its owner's graveyard,
    // and only that way from there (its targets from `target_options` with
    // `transformed`).
    if in_graveyard && let Ok((mana, other)) = crate::mechanics::disturb::cost(&obj.card) {
        out.push(KeywordCostOption::new(
            AlternativeCost::Disturb,
            tr!("cast-keyword-disturb"),
            costs_text(&mana, &other),
            true,
        ));
    }
    // Rule 702.162a: More Than Meets the Eye, cast converted from wherever
    // it may be cast (its targets from `target_options` with
    // `transformed`).
    if let Ok(mana) = crate::mechanics::more_than_meets_the_eye::cost(&obj.card) {
        out.push(KeywordCostOption::new(
            AlternativeCost::MoreThanMeetsTheEye,
            tr!("cast-keyword-more-than-meets-the-eye"),
            KeywordCostWords::cost(mana.to_string()),
            false,
        ));
    }
    // Rules 702.196a-b: beam me up, from its owner's graveyard, printed
    // or granted (613.1f), each named by its instance (118.9a), with the
    // creatures it may return; only instants and sorceries.
    let spell_card = obj.card.has_type(crate::card::CardType::Instant)
        || obj.card.has_type(crate::card::CardType::Sorcery);
    if in_graveyard && spell_card {
        let as_cast = state.abilities_as_cast(id, player);
        let beams = crate::mechanics::beam_me_up::instances(&as_cast);
        let only = beams.len() == 1;
        for (i, (cost, _)) in beams.iter().enumerate() {
            let Some(mana) = cost.for_card(&obj.card) else {
                continue;
            };
            let candidates =
                crate::mechanics::beam_me_up::return_candidates(state, player, id, Some(i));
            let description = tr!(
                "cast-return-to-hand",
                what = tr!("cast-returned-beam-me-up")
            );
            let mut option = KeywordCostOption::new(
                AlternativeCost::BeamMeUp,
                tr!("cast-keyword-beam-me-up"),
                KeywordCostWords::cost(comma_list(vec![mana.to_string(), description.clone()])),
                only,
            );
            option.costs = vec![
                CostChoice::new(CostChoiceKind::Return, description)
                    .count(1)
                    .candidates(candidates),
            ];
            option.instance = Some(i);
            out.push(option);
        }
    }
    out.extend(escape_options);
    out.extend(flashback_options);
    out.extend(foretell_options);
    // Rule 118.9: a printed alternative cost with parts that aren't mana
    // ("you may pay 1 life and exile a blue card from your hand rather than
    // pay this spell's mana cost"), while its condition holds.
    for a in &state.abilities_as_cast(id, player) {
        let Ability::AlternativeCost {
            cost,
            condition,
            additional,
            ..
        } = a
        else {
            continue;
        };
        if additional.is_empty()
            || condition.as_ref().is_some_and(|c| {
                !crate::engine::resolve::condition_holds(state, c, player, Some(id), false)
            })
        {
            continue;
        }
        let mut option = KeywordCostOption::new(
            AlternativeCost::Printed,
            tr!("cast-keyword-alternative-cost"),
            KeywordCostWords::cost(mana_and_other(cost, additional)),
            only_way_from_here(state, id, AlternativeCost::Printed),
        );
        option.costs = cost_choices(state, player, id, additional);
        out.push(option);
    }
    // Rule 702.152a: blitz, printed or granted to the spell as it's cast
    // (610.5), wherever it may be cast (`cast_info_of` leaves out where it may
    // not be), required from the graveyard "using its blitz ability" (601.3);
    // each named by its instance if there are several (118.9a).
    let as_cast = state.abilities_as_cast(id, player);
    let blitz = crate::mechanics::blitz::instances(&as_cast);
    for (i, (cost, other)) in blitz.iter().enumerate() {
        // Rule 118.6: "equal to its mana cost" with no mana cost.
        let Some(mana) = cost.for_card(&obj.card) else {
            continue;
        };
        let mut option = KeywordCostOption::new(
            AlternativeCost::Blitz,
            tr!("cast-keyword-blitz"),
            costs_text(&mana, other),
            only_way_from_here(state, id, AlternativeCost::Blitz),
        );
        option.instance = (blitz.len() > 1).then_some(i);
        out.push(option);
    }
    // Rule 702.173a: freerunning, printed or granted to the spell as it's
    // cast (610.5), each named by its instance (118.9a), once an Assassin
    // its caster controlled has dealt combat damage to a player.
    if crate::mechanics::freerunning::available(state, player, id, &as_cast) {
        for (i, (mana, other)) in crate::mechanics::freerunning::instances(&as_cast)
            .into_iter()
            .enumerate()
        {
            let words = comma_list(
                (!mana.symbols.is_empty() || other.is_empty())
                    .then(|| mana.to_string())
                    .into_iter()
                    .chain(describe_costs(other))
                    .collect(),
            );
            let mut option = KeywordCostOption::new(
                AlternativeCost::Freerunning,
                tr!("cast-keyword-freerunning"),
                KeywordCostWords::cost(words),
                false,
            );
            option.costs = cost_choices(state, player, id, other);
            option.instance = Some(i);
            out.push(option);
        }
    }
    out
}

/// Whether a play permission requires the card be cast by waterbending
/// {X}, X its mana value (rules 118.9b, 701.67a).
fn waterbend_required(state: &GameState, id: ObjectId) -> bool {
    state
        .object(id)
        .is_some_and(|o| o.zone != Zone::Hand(o.owner))
        && state
            .permissions_to_play(caster(state, id), id)
            .any(|p| p.waterbend_for_mana_value)
}
