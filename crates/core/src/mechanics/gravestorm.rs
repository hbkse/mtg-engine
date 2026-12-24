//! Gravestorm (rule 702.69): a triggered ability that functions on the
//! stack, "When you cast this spell, copy it for each permanent that was
//! put into a graveyard from the battlefield this turn. If the spell has
//! any targets, you may choose new targets for any of the copies"
//! (702.69a); each instance triggers separately (702.69b).
//!
//! Built like storm (`mechanics::storm`): "when you cast this spell" copying
//! it the number of this turn's zone changes from the battlefield to a
//! graveyard (`Amount::CountEvents`), counted as the trigger resolves; tokens
//! count, since they're put into the graveyard before they cease to exist
//! (111.7, 704.5d).

use crate::ability::{Ability, Trigger};
use crate::effect::{Amount, Effect, Objects};
use crate::event::EventFilter;
use crate::target::ObjectFilter;

impl Ability {
    /// Gravestorm (rule 702.69a).
    pub fn gravestorm() -> Ability {
        Self::triggered(
            Trigger::you_cast_this_spell(),
            vec![],
            Effect::copy_spell(Objects::Triggering).times(Amount::count_this_turn(EventFilter::dies(
                ObjectFilter::permanent(),
            ))),
        )
        .with_text("Gravestorm (When you cast this spell, copy it for each permanent put into a graveyard this turn. You may choose new targets for the copies.)")
    }
}
