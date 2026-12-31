//! Facing a dilemma (rule 700.17): "A player faces a dilemma whenever they
//! choose one or more modes for a spell or ability."
//!
//! Built as one event, `GameEvent::ModesChosen`, recorded by [`face`] at
//! the three moments a player chooses modes: as a modal spell is cast
//! (601.2b, `casting::cast_spell`; spree and tiered spells too, and the
//! opponent who chooses under 700.2e is the one who faces it), as a modal
//! ability is activated (602.2b, `casting::activate_ability`) and as a
//! modal triggered or reflexive ability is put on the stack (603.3c,
//! `triggers::choose_mode`, once per ability on its first mode; "choose one
//! at random" too, which cards call choosing modes at random). Choosing no
//! mode isn't facing a dilemma, nor are a copy's modes (707.10: copied, not
//! chosen).
//!
//! Cards read it like any event: "whenever you face a dilemma" is
//! [`Trigger::faces_dilemma`], "if you faced a dilemma this turn" is
//! [`Condition::faced_dilemma_this_turn`], "for each dilemma you've faced
//! this turn" is [`Amount::dilemmas_faced_this_turn`] (one per spell or
//! ability, 700.17).

use crate::ability::{Trigger, Who};
use crate::effect::{Amount, Condition};
use crate::event::{EventFilter, EventKind, GameEvent};
use crate::ids::{ObjectId, PlayerId};
use crate::state::GameState;

impl EventFilter {
    /// Rule 700.17: [who] faced a dilemma.
    pub fn faced_dilemma(who: Who) -> EventFilter {
        EventFilter::new(EventKind::ModesChosen).by(who)
    }
}

impl Trigger {
    /// "Whenever [who] face(s) a dilemma" (rule 700.17). The player is
    /// `PlayerRef::Triggering`.
    pub fn faces_dilemma(who: Who) -> Trigger {
        Trigger::On(EventFilter::faced_dilemma(who))
    }
}

impl Condition {
    /// "If you faced a dilemma this turn" (rule 700.17).
    pub fn faced_dilemma_this_turn() -> Condition {
        Condition::happened_this_turn(EventFilter::faced_dilemma(Who::You))
    }
}

impl Amount {
    /// "For each dilemma you've faced this turn" (rule 700.17: the spells
    /// and abilities you chose one or more modes for this turn).
    pub fn dilemmas_faced_this_turn() -> Amount {
        Amount::count_this_turn(EventFilter::faced_dilemma(Who::You))
    }
}

/// Rule 700.17: `player` chose one or more modes for a spell or ability
/// (the spell, or the ability's source, is `source`): they face a dilemma.
pub(crate) fn face(s: &mut GameState, player: PlayerId, source: ObjectId) {
    crate::engine::triggers::fire(s, GameEvent::ModesChosen { player, source });
}
