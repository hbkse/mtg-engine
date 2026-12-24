//! Persist (rule 702.79) and undying (rule 702.93): "when this dies, if it
//! had no [kind] counters on it, return it with one": a triggered ability
//! with an intervening "if" (603.4), built from existing primitives.

use crate::ability::{Ability, Trigger};
use crate::effect::{Amount, Condition, Effect};
use crate::object::CounterKind;
use crate::target::ObjectFilter;

impl Ability {
    /// Persist (rule 702.79a): "When this permanent is put into a graveyard
    /// from the battlefield, if it had no -1/-1 counters on it, return it to
    /// the battlefield under its owner's control with a -1/-1 counter on
    /// it."
    pub fn persist() -> Ability {
        Self::return_with_counter_unless_it_had_one(CounterKind::MinusOneMinusOne)
            .with_text("Persist")
    }

    /// Undying (rule 702.93a): the same with +1/+1 counters.
    pub fn undying() -> Ability {
        Self::return_with_counter_unless_it_had_one(CounterKind::PlusOnePlusOne)
            .with_text("Undying")
    }

    fn return_with_counter_unless_it_had_one(counter: CounterKind) -> Ability {
        // The card in the graveyard is what it triggered on; whether it had
        // the counter is judged as it last existed (603.10a).
        Self::triggered_if(
            Trigger::this_dies(),
            Condition::Not(Box::new(Condition::Matches {
                what: crate::effect::Objects::Triggering,
                filter: ObjectFilter::in_zone(crate::target::FilterZone::Any)
                    .with_counter(counter.clone()),
            })),
            vec![],
            Effect::PutOntoBattlefield {
                what: crate::effect::Objects::Triggering,
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![(counter, Amount::Fixed(1))],
            },
        )
    }
}
