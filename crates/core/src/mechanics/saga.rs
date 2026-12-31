//! Saga cards (rule 715): lore counters, chapter abilities and the
//! sacrifice after the final chapter.
//!
//! Rules implemented here:
//! - 205.3h: a Saga is an enchantment with the subtype Saga
//!   (`CardDefinition::saga`); 715.1a: a Saga creature's other abilities
//!   are ordinary abilities.
//! - 715.2 / 715.2a / 107.15: a chapter symbol is a keyword ability
//!   representing a triggered ability, a chapter ability
//!   (`Ability::chapter`, `Trigger::Chapter`); 715.2b / 107.15a: "{rN}—"
//!   triggers when lore counters are put on it and their number goes from
//!   less than N to at least N (matched in `triggers::trigger_hits`);
//!   715.2c / 107.15b: "{rN1}, {rN2}—" is one such ability per numeral.
//! - 715.2d / 715.2e: the final chapter number is the greatest among its
//!   chapter abilities (`final_chapter_number`); "whenever the final
//!   chapter ability of a Saga resolves" (`Trigger::final_chapter_resolves`).
//! - 715.3: Sagas track their progress with lore counters
//!   (`CounterKind::lore`); 715.3a: a Saga without read ahead enters with
//!   a lore counter, a replacement effect (614.1c,
//!   `intrinsic_entering_counters`), so its chapter I triggers as it enters
//!   (122.6: those counters count as being put on it); 715.3b: one with
//!   read ahead enters with the number chosen as it enters instead
//!   (`mechanics::read_ahead`).
//! - 715.3c / 505.4 / 703.4f: as its controller's precombat main phase
//!   begins, a turn-based action puts a lore counter on each Saga they
//!   control with chapter abilities (`add_lore_counters`), without the
//!   stack.
//! - 715.4 / 704.5s: a Saga with chapter abilities and at least its final
//!   chapter number of lore counters is sacrificed as a state-based
//!   action, unless it's the source of a chapter ability that has
//!   triggered but not yet left the stack (`to_sacrifice`).
//!
//! Extension points: `mechanics::intrinsic_entering_counters` (715.3a),
//! `mechanics::precombat_main_actions` (715.3c) and
//! `mechanics::state_based_sacrifices` (715.4).

use crate::ability::{Ability, Trigger};
use crate::card::CardDefinition;
use crate::effect::Effect;
use crate::engine::resolve::{CountersFrom, put_counters_from};
use crate::event::{EventFilter, EventKind};
use crate::ids::ObjectId;
use crate::object::CounterKind;
use crate::state::GameState;
use crate::target::{ObjectFilter, TargetSpec};

impl CardDefinition {
    /// An enchantment Saga (rules 303.5, 205.3h); its chapters are added
    /// with `Ability::chapter`.
    pub fn saga(oracle_id: crate::card::OracleId, name: &str, cost: &str) -> Self {
        CardDefinition::enchantment(oracle_id, name, cost).with_subtypes(&["Saga"])
    }
}

impl Ability {
    /// A chapter ability, "{rN}—[effect]" or "{rN1}, {rN2}—[effect]" (rules
    /// 715.2b-c): `chapters` are its numerals. Its text is the chapter's
    /// line of oracle text (`with_text`).
    pub fn chapter(chapters: &[u32], targets: Vec<TargetSpec>, effect: Effect) -> Ability {
        Ability::triggered(Trigger::Chapter(chapters.to_vec()), targets, effect)
    }
}

/// Rule 715.2d: the greatest chapter number among `abilities`, or `None`
/// if none is a chapter ability (the rule's final chapter number 0, for a
/// Saga the chapter rules then ignore: 715.3c, 715.4).
pub fn final_chapter_number(abilities: &[Ability]) -> Option<u32> {
    abilities
        .iter()
        .filter_map(|a| match a {
            Ability::Triggered(t) => match &t.trigger {
                Trigger::Chapter(chapters) => chapters.iter().copied().max(),
                _ => None,
            },
            _ => None,
        })
        .max()
}

/// Rules 715.2c-d: whether ability `index` of `saga` (as it is, or last
/// existed on the battlefield), triggered for the chapter `numeral`, is its
/// final chapter ability. "{rN1}, {rN2}—" is an ability for each numeral, so
/// only the one for the greatest is. The numeral is what a chapter ability
/// carries as its event's amount (`triggers::trigger_hits`).
pub(crate) fn is_final_chapter(
    s: &GameState,
    saga: ObjectId,
    index: Option<usize>,
    numeral: i32,
) -> bool {
    let final_one = |abilities: &[Ability]| {
        index
            .and_then(|i| abilities.get(i))
            .is_some_and(is_chapter_ability)
            && final_chapter_number(abilities).is_some_and(|last| last as i32 == numeral)
    };
    match s.last_known_object(saga) {
        // Rule 113.7a: one that has left, as it last existed.
        Some(o) if !o.is_on_battlefield() || s.object(saga).is_none() => {
            final_one(&o.card.abilities)
        }
        Some(_) => final_one(&s.ability_list(saga)),
        None => false,
    }
}

fn is_chapter_ability(a: &Ability) -> bool {
    matches!(a, Ability::Triggered(t) if matches!(t.trigger, Trigger::Chapter(_)))
}

/// An ability has resolved: (its source, which of its abilities it is, its
/// event's amount).
pub(crate) fn ability_resolved(
    s: &mut GameState,
    (source, index, numeral): (ObjectId, Option<usize>, i32),
) {
    if is_final_chapter(s, source, index, numeral) {
        let event = crate::event::GameEvent::FinalChapterResolved { object: source };
        crate::engine::triggers::fire(s, event);
    }
}

impl Trigger {
    /// "Whenever the final chapter ability of [a Saga] resolves" (rule
    /// 715.2d); that Saga is `Objects::Triggering`.
    pub fn final_chapter_resolves(saga: ObjectFilter) -> Trigger {
        Trigger::On(EventFilter::new(EventKind::FinalChapterResolved).object(saga))
    }
}

/// Whether the object's characteristics make it a Saga (rule 205.3h).
pub(crate) fn is_saga(card: &CardDefinition) -> bool {
    card.subtypes.iter().any(|t| t == "Saga")
}

/// Rule 715.3a: the counters a Saga's intrinsic "this Saga enters with a
/// lore counter on it" puts on it; 715.3b: a Saga with read ahead enters
/// with the chosen number instead (702.155b, `read_ahead`).
pub(crate) fn intrinsic_entering_counters(
    obj: &crate::object::GameObject,
    card: &CardDefinition,
) -> Option<(CounterKind, u32)> {
    is_saga(card).then(|| {
        (
            CounterKind::lore(),
            super::read_ahead::entering_lore(obj, card).unwrap_or(1),
        )
    })
}

/// Rules 715.3c / 505.4 / 703.4f: as the active player's precombat main
/// phase begins, they put a lore counter on each Saga they control with
/// one or more chapter abilities.
pub(crate) fn add_lore_counters(s: &mut GameState) {
    let player = s.turn.active_player;
    let sagas: Vec<ObjectId> = s.with_layers(|| {
        s.permanents()
            .filter(|o| o.controller == player)
            .filter(|o| {
                s.characteristics_arc(o.id)
                    .is_some_and(|c| is_saga(&c) && final_chapter_number(&c.abilities).is_some())
            })
            .map(|o| o.id)
            .collect()
    });
    for saga in sagas {
        // Rule 614.16: a turn-based action isn't an effect.
        let from = CountersFrom::CostOrGame;
        put_counters_from(s, saga, &CounterKind::lore(), 1, player, from);
    }
}

/// Rules 715.4 / 704.5s: the Sagas whose controllers sacrifice them now:
/// with one or more chapter abilities, at least their final chapter number
/// of lore counters, and not the source of a chapter ability that has
/// triggered but not yet left the stack (waiting to be put on it, or on
/// it).
pub(crate) fn to_sacrifice(s: &GameState) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| {
            let Some(card) = s.characteristics_arc(o.id) else {
                return false;
            };
            if !is_saga(&card) {
                return false;
            }
            let Some(last) = final_chapter_number(&card.abilities) else {
                return false;
            };
            o.counter(&CounterKind::lore()) >= last && !chapter_waiting(s, o.id, &card.abilities)
        })
        .map(|o| o.id)
        .collect()
}

/// Whether a chapter ability of `saga` (with `abilities`) has triggered and
/// not yet left the stack. Triggered abilities remember which of their
/// source's abilities they are (`ability_index`); delayed and reflexive
/// ones a chapter creates don't, and don't count.
fn chapter_waiting(s: &GameState, saga: ObjectId, abilities: &[Ability]) -> bool {
    let is_chapter = |index: Option<usize>| {
        index
            .and_then(|i| abilities.get(i))
            .is_some_and(is_chapter_ability)
    };
    s.pending_triggers
        .iter()
        .any(|p| p.source == saga && is_chapter(p.ability_index))
        || s.stack
            .iter()
            .any(|e| e.triggered && e.source_object() == saga && is_chapter(e.ability_index))
}
