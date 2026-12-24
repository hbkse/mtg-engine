//! Training (rule 702.149): a triggered ability, "Whenever this creature
//! and at least one other creature with power greater than this
//! creature's power attack, put a +1/+1 counter on this creature"
//! (702.149a); each instance triggers separately (702.149b). It's built
//! from `Trigger::While` (the other attacker is part of the trigger event,
//! checked as it attacks) and `Effect::Train`, which fires
//! `GameEvent::Trained` when it put counters: "whenever this creature
//! trains" (702.149c, `Trigger::trains()`).

use crate::ability::{Ability, Trigger};
use crate::effect::{Aggregate, Amount, Condition, Effect, Objects, Quantity};
use crate::event::{EventFilter, EventKind, EventPredicate};
use crate::target::ObjectFilter;

impl Ability {
    /// Training (rule 702.149a).
    pub fn training() -> Ability {
        let greater = ObjectFilter::creature()
            .attacking()
            .other()
            .min_power_amount(Amount::Plus(
                Box::new(Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                }),
                1,
            ));
        Self::triggered(
            Trigger::While {
                trigger: Box::new(Trigger::this_attacks()),
                condition: Condition::AmountAtLeast {
                    amount: Amount::Aggregate {
                        over: Objects::Matching(greater),
                        what: Aggregate::Count,
                    },
                    n: 1,
                },
            },
            vec![],
            Effect::Train(Objects::This),
        )
        .with_text("Training (Whenever this creature attacks with another creature with greater power, put a +1/+1 counter on this creature.)")
    }
}

impl Trigger {
    /// "Whenever this creature trains" (rule 702.149c).
    pub fn trains() -> Trigger {
        Trigger::On(
            EventFilter::new(EventKind::Trained)
                .with(EventPredicate::Object(ObjectFilter::attached_self())),
        )
    }
}
