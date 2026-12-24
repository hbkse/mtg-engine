//! Prowess (rule 702.108): a triggered ability, built from `Trigger::casts`
//! and a pump; nothing in the engine knows about it.

use crate::ability::{Ability, Trigger, Who};
use crate::effect::Effect;
use crate::target::ObjectFilter;

impl Ability {
    /// Prowess (rule 702.108a): "Whenever you cast a noncreature spell, this
    /// creature gets +1/+1 until end of turn."
    pub fn prowess() -> Ability {
        Self::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().not_type(crate::card::CardType::Creature)),
            vec![],
            Effect::pump_self(1, 1),
        )
        .with_text("Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)")
    }
}
