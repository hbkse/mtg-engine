//! Battles (rule 310): defense, the protector, attacking a battle, and
//! the Siege's defeat.
//!
//! How it's built:
//! - 310.1 / 310.2 / 310.3 / 205.3q: a battle card is cast like any
//!   permanent spell (`CardDefinition::battle`, with its battle types);
//!   310.4 / 310.4a: its printed defense is `CardDefinition::defense`.
//! - 310.4b: "This permanent enters with a number of defense counters on it
//!   equal to its printed defense number", a replacement effect (614.1c),
//!   through `mechanics::intrinsic_entering_counters`; 310.4c / 122.1g: on
//!   the battlefield its defense is its defense counters (`defense`).
//! - 310.9 / 310.9a / 310.12a: its protector (`GameObject::protector`) is
//!   chosen as it enters (`zones::enter_battlefield`): a Siege's among its
//!   controller's opponents (`protector_candidates`), asked with
//!   `Decision::ChoosePlayer { protector: true }` only when there are
//!   several; any other battle's is its controller (310.9a, no battle
//!   type). 310.9f / 310.9g: one at a time, kept if it stops being a
//!   battle.
//! - 310.5 / 310.9b / 506.2 / 508.1b: a battle whose protector is a
//!   defending player may be attacked (`AttackTarget::Battle`), a Siege by
//!   its own controller, never by its protector (`combat::attack_targets`);
//!   310.9c / 509.1a: only its protector's creatures block its attackers,
//!   and 310.9d / 508.5: the protector is the "defending player" of a
//!   creature attacking it (`combat::attack_target_controller`).
//! - 310.6 / 120.3h: damage to a battle removes that many defense counters
//!   (`damage::deal_simultaneously`); 120.4a / 120.10: excess damage to a battle is
//!   the damage beyond its defense.
//! - 310.7 / 310.8 / 704.5v / 704.5w: a battle with 0 defense goes to its
//!   owner's graveyard, a Siege unless it's the source of an ability that
//!   has triggered but not yet left the stack (`to_graveyard`, called by
//!   `sba::check`).
//! - 310.10: a battle attached to something becomes unattached (`sba`).
//! - 310.11 / 704.5x-y / 310.12a: a battle with a protector who can't be
//!   it (a Siege's that controls it), or with none and no creature
//!   attacking it, gets a new one, or goes to its owner's graveyard if none
//!   can be chosen (`protector_repairs`). In a two-player game there is
//!   only one candidate; with more, the first opponent in turn order is
//!   taken (a multiplayer-only choice, `rules/SKIPPED.md`).
//! - 310.12b: every Siege has the intrinsic triggered ability "When the
//!   last defense counter is removed from this permanent, exile it, then
//!   you may cast it transformed without paying its mana cost"
//!   (`siege_trigger`, given by the layer system like a basic land's mana
//!   ability, `layers::compute`): 712.8a / 712.6b: the spell has its back
//!   face up (`Effect::CastIfAble::transformed`), 712.6d: with its front
//!   face's mana value; 712.10: a permanent spell enters transformed.
//! - 506.3f / 506.3g / 508.1a / 509.1a: a battle never attacks or blocks.

use crate::ability::{Ability, DamageRecipient, Trigger, Who};
use crate::card::{CardDefinition, CardType, OracleId};
use crate::effect::{Effect, Objects, PlayerRef};
use crate::event::{EventFilter, EventKind, EventPredicate};
use crate::ids::{ObjectId, PlayerId};
use crate::object::CounterKind;
use crate::state::GameState;
use crate::target::ObjectFilter;

impl CardDefinition {
    /// A battle card (rule 310) with its battle types (205.3q, "Siege") and
    /// printed defense (310.4a).
    pub fn battle(
        oracle_id: OracleId,
        name: &str,
        cost: &str,
        subtypes: &[&str],
        defense: u32,
    ) -> Self {
        let mut c = CardDefinition::base(
            Some(oracle_id),
            name,
            Some(CardDefinition::cost(cost)),
            vec![CardType::Battle],
        );
        c.subtypes = subtypes.iter().map(|s| s.to_string()).collect();
        c.defense = Some(defense);
        c
    }
}

impl Trigger {
    /// "Whenever [filter] deals combat damage to a player or battle": once for
    /// each player and each battle it deals combat damage to (rules 510.2,
    /// 603.2c). Dealt to a player, the source is `Objects::Triggering` and the
    /// player `PlayerRef::Triggering`; dealt to a battle, the battle is
    /// `Objects::Triggering` and the source `Objects::TriggeringOther`. The
    /// damage is `Amount::EventAmount`.
    pub fn deals_combat_damage_to_player_or_battle(source: ObjectFilter) -> Trigger {
        Trigger::deals_damage_to_player_or_battle(source, Some(true), Who::Any)
    }

    /// "Whenever [filter] deals [combat / noncombat] damage to [a player /
    /// an opponent] or battle" (rules 120.3, 310.6): as
    /// `deals_combat_damage_to_player_or_battle`, the player matching `who`.
    pub fn deals_damage_to_player_or_battle(
        source: ObjectFilter,
        combat: Option<bool>,
        who: Who,
    ) -> Trigger {
        let mut to_battle = EventFilter::new(EventKind::DamageDealt)
            .source(source.clone())
            .object(ObjectFilter::permanent().with_type(CardType::Battle));
        if let Some(c) = combat {
            to_battle = to_battle.with(EventPredicate::Combat(c));
        }
        Trigger::AnyOf(vec![
            Trigger::deals_damage(source, combat, DamageRecipient::Player(who)),
            Trigger::On(to_battle),
        ])
    }
}

/// Whether these characteristics are a battle's (rule 310).
pub(crate) fn is_battle(card: &CardDefinition) -> bool {
    card.has_type(CardType::Battle)
}

/// Rule 310.12: a Siege is a battle with the subtype Siege.
pub(crate) fn is_siege(card: &CardDefinition) -> bool {
    is_battle(card) && card.subtypes.iter().any(|t| t == "Siege")
}

/// Rule 310.4b: the defense counters a battle intrinsically enters with
/// (614.1c): as many as its printed defense.
pub(crate) fn intrinsic_entering_counters(card: &CardDefinition) -> Option<(CounterKind, u32)> {
    match card.defense {
        Some(d) if is_battle(card) && d > 0 => Some((CounterKind::defense(), d)),
        _ => None,
    }
}

/// Rule 310.4c: the defense of a battle on the battlefield: its defense
/// counters.
pub(crate) fn defense(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .map_or(0, |o| o.counter(&CounterKind::defense()))
}

/// Rule 310.12b: a Siege's intrinsic triggered ability. "Exile it" exiles
/// the Siege only while it's still this permanent (400.7), and "cast it"
/// is the card exiled this way: one that wasn't exiled, or that can't be
/// cast transformed (a token, a card that isn't a transforming
/// double-faced card, 712.8a), stays where it is.
pub fn siege_trigger() -> Ability {
    Ability::triggered(
        Trigger::counters_removed(ObjectFilter::attached_self(), CounterKind::defense(), true),
        vec![],
        Effect::seq(vec![
            Effect::Exile {
                what: Objects::Matching(ObjectFilter::attached_self()),
                until_source_leaves: false,
            }
            .named("exiled"),
            Effect::cast_transformed(Objects::named("exiled"), PlayerRef::Controller),
        ]),
    )
    .with_text(SIEGE_TRIGGER_TEXT)
}

/// Rule 310.12b's wording of the Siege's intrinsic ability.
pub const SIEGE_TRIGGER_TEXT: &str = "When the last defense counter is removed from this permanent, exile it, then you may cast it transformed without paying its mana cost.";

/// Rule 310.12b (as 305.6 for basic land types): the abilities an object
/// has because of its battle type, added in the layer system once its
/// types are known (layer 4) and before abilities are added or removed
/// (layer 6).
pub(crate) fn intrinsic_abilities(card: &CardDefinition) -> Option<Ability> {
    is_siege(card).then(siege_trigger)
}

impl Effect {
    /// "[Player] may cast [the card] transformed without paying its mana
    /// cost" (rules 712.8a, 712.6b, 608.2g): cast while this resolves with
    /// its back face up, or declined.
    pub fn cast_transformed(what: Objects, player: PlayerRef) -> Effect {
        Effect::CastIfAble {
            less: 0,
            what,
            player,
            free: true,
            optional: true,
            exiled_instead_of_graveyard: false,
            cost: None,
            any_mana: false,
            transformed: true,
            face_down: false,
            spell_max_mana_value: None,
            spells: None,
        }
    }
}

/// Rules 310.9a / 310.12a: the players `controller` may choose as the
/// protector of a battle with these characteristics: an opponent for a
/// Siege; for a battle with no battle type, only its controller.
pub(crate) fn protector_candidates(
    s: &GameState,
    card: &CardDefinition,
    controller: PlayerId,
) -> Vec<PlayerId> {
    if is_siege(card) {
        s.opponents(controller)
    } else {
        vec![controller]
    }
}

/// Rule 310.9b: whether `battle` (on the battlefield, still a battle) is
/// one `attacker_controller` may attack, or a creature of theirs may go on
/// attacking: its protector is a defending player for them — an opponent,
/// in a two-player game the only one — and not themselves; 506.4: a battle
/// whose controller changed so that its protector can't protect it (a
/// Siege its protector controls) is no longer being attacked.
pub(crate) fn attackable_by(
    s: &GameState,
    battle: ObjectId,
    attacker_controller: PlayerId,
) -> bool {
    let Some(o) = s.object(battle).filter(|o| o.is_on_battlefield()) else {
        return false;
    };
    let Some(chars) = s.characteristics_arc(battle) else {
        return false;
    };
    if !is_battle(&chars) {
        return false;
    }
    o.protector.is_some_and(|p| {
        p != attacker_controller
            && s.opponents(attacker_controller).contains(&p)
            && !(is_siege(&chars) && p == o.controller)
    })
}

/// Rules 310.7 / 310.8 / 704.5v / 704.5w: battles with 0 defense, which go
/// to their owners' graveyards — a Siege only if it isn't the source of an
/// ability that has triggered but not yet left the stack (waiting to be put
/// on it, or on it).
pub(crate) fn to_graveyard(s: &GameState) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| {
            let Some(chars) = s.characteristics_arc(o.id) else {
                return false;
            };
            is_battle(&chars)
                && o.counter(&CounterKind::defense()) == 0
                && !(is_siege(&chars) && trigger_waiting(s, o.id))
        })
        .map(|o| o.id)
        .collect()
}

/// Whether `id` is the source of an ability that has triggered and hasn't
/// left the stack yet.
fn trigger_waiting(s: &GameState, id: ObjectId) -> bool {
    s.pending_triggers.iter().any(|p| p.source == id)
        || s.stack
            .iter()
            .any(|e| e.triggered && e.source_object() == id)
}

/// What a protector check found for one battle (rules 310.11 / 704.5x).
pub(crate) enum ProtectorRepair {
    /// It gets this player as its new protector.
    NewProtector(ObjectId, PlayerId),
    /// No player can be chosen: it goes to its owner's graveyard.
    ToGraveyard(ObjectId),
}

/// Rules 310.11 / 704.5x-y / 310.12a: battles whose protector is a player
/// who can't be it (a Siege's controller), and those not being attacked whose
/// protector is missing or not in the game: its controller chooses another among
/// the candidates (the first in turn order: with two players there is one),
/// or it goes to its owner's graveyard if there is none.
pub(crate) fn protector_repairs(s: &GameState) -> Vec<ProtectorRepair> {
    let mut out = vec![];
    for o in s.permanents() {
        let Some(chars) = s.characteristics_arc(o.id) else {
            continue;
        };
        if !is_battle(&chars) {
            continue;
        }
        let candidates = protector_candidates(s, &chars, o.controller);
        let designated = o.protector.filter(|p| s.player(*p).in_game());
        let attacked = s
            .permanents()
            .any(|a| a.attacking == Some(crate::object::AttackTarget::Battle(o.id)));
        // Rule 704.5x: one without a protector waits while it's attacked;
        // 704.5y: one whose protector can't be it doesn't.
        if designated.map_or(attacked, |p| candidates.contains(&p)) {
            continue;
        }
        out.push(match candidates.first() {
            Some(p) => ProtectorRepair::NewProtector(o.id, *p),
            None => ProtectorRepair::ToGraveyard(o.id),
        });
    }
    out
}
