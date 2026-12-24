//! Read ahead (rule 702.155): a keyword of some Sagas (`Keyword::ReadAhead`,
//! `Ability::read_ahead()`).
//!
//! - 702.155b / 715.3b: a Saga with read ahead has the intrinsic abilities
//!   "As this Saga enters, choose a number between one and this Saga's
//!   final chapter number" and "This Saga enters with the chosen number of
//!   lore counters on it", replacement effects (614.1c) instead of 715.3a's
//!   one lore counter. The choice is an "as this enters" choice (614.12a),
//!   asked by `zones::ask_enter_choice` as `EnterChoiceKind::Number` and
//!   kept as the permanent's `chosen_number` ([`chapter_choice`]); the
//!   counters are its intrinsic entering counters
//!   (`saga::intrinsic_entering_counters`, [`entering_lore`]).
//! - 702.155a: its chapter abilities can't trigger the turn it entered the
//!   battlefield unless it has exactly the number of lore counters in the
//!   chapter's symbol ([`chapter_may_trigger`], read by
//!   `triggers::trigger_hits` for `Trigger::Chapter`).
//! - 702.155c: several instances are redundant (each is only a flag here).

use crate::ability::{Ability, Keyword};
use crate::card::CardDefinition;
use crate::ids::ObjectId;
use crate::object::GameObject;
use crate::state::GameState;

impl Ability {
    /// Read ahead (rule 702.155a).
    pub fn read_ahead() -> Ability {
        Ability::Keyword(Keyword::ReadAhead)
    }
}

fn has_read_ahead(card: &CardDefinition) -> bool {
    card.abilities
        .contains(&Ability::Keyword(Keyword::ReadAhead))
}

/// Rules 702.155b / 715.3b / 614.12: the greatest number the entering
/// permanent `id` may choose, if it's a Saga with read ahead (as it would
/// exist on the battlefield) that hasn't chosen yet and has chapter
/// abilities to choose among.
pub(crate) fn chapter_choice(s: &GameState, id: ObjectId) -> Option<u32> {
    let obj = s.object(id)?;
    if obj.chosen_number.is_some() || obj.face_down_as.is_some() {
        return None;
    }
    let card = s.characteristics_arc(id)?;
    if !super::saga::is_saga(&card) || !has_read_ahead(&card) {
        return None;
    }
    super::saga::final_chapter_number(&card.abilities)
}

/// Rule 702.155b: the lore counters a Saga with read ahead enters with (the
/// chosen number), or `None` for one without read ahead (715.3a's one).
pub(crate) fn entering_lore(obj: &GameObject, card: &CardDefinition) -> Option<u32> {
    has_read_ahead(card).then(|| obj.chosen_number.unwrap_or(1).max(1))
}

/// Rule 702.155a: whether chapter `n` of the Saga `id` may trigger now that
/// it has `total` lore counters: always, unless it has read ahead and
/// entered the battlefield this turn, when only with exactly `n`.
pub(crate) fn chapter_may_trigger(s: &GameState, id: ObjectId, n: u32, total: u32) -> bool {
    if total == n {
        return true;
    }
    let Some(obj) = s.object(id) else {
        return true;
    };
    let entered_this_turn = obj.is_on_battlefield() && obj.zone_entered_turn == s.turn.number;
    !(entered_this_turn
        && s.characteristics_arc(id)
            .is_some_and(|c| has_read_ahead(&c)))
}
