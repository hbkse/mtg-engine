//! Evolve (rule 702.100): a triggered ability, "Whenever a creature you
//! control enters, if that creature's power is greater than this
//! creature's power and/or that creature's toughness is greater than this
//! creature's toughness, put a +1/+1 counter on this creature" (702.100a).
//!
//! Built from `Ability::triggered_if` (the intervening "if" is checked as
//! it triggers and again as it resolves, 603.4; the entering creature
//! is `Objects::Triggering` and is judged as it is now or last
//! existed, 608.2h) and `Effect::Evolve`, which fires `GameEvent::Evolved`
//! when it put counters: "whenever this creature evolves" (702.100b,
//! `Trigger::evolves()`). 702.100a: power is compared to power and
//! toughness to toughness. 702.100c: a noncreature source can't evolve
//! (its condition requires it to be a creature). 702.100d: each instance
//! triggers separately.

use crate::ability::{Ability, Trigger};
use crate::effect::{Amount, Condition, Effect, Objects, Quantity};
use crate::event::{EventFilter, EventKind, EventPredicate};
use crate::target::{ObjectFilter, Predicate};

fn this_plus_one(what: Quantity) -> Amount {
    Amount::Plus(
        Box::new(Amount::Quantity {
            of: Objects::This,
            what,
        }),
        1,
    )
}

impl Ability {
    /// Evolve (rule 702.100a).
    pub fn evolve() -> Ability {
        let greater = ObjectFilter::creature().any_of(vec![
            ObjectFilter::creature().min_power_amount(this_plus_one(Quantity::Power)),
            ObjectFilter::creature().with(Predicate::ToughnessAmount {
                min: Some(Box::new(this_plus_one(Quantity::Toughness))),
                max: None,
            }),
        ]);
        Self::triggered_if(
            Trigger::enters(ObjectFilter::creature().you_control()),
            Condition::All(vec![
                // Rule 702.100c.
                Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::creature(),
                },
                // Rule 702.100b.
                Condition::Matches {
                    what: Objects::Triggering,
                    filter: greater,
                },
            ]),
            vec![],
            Effect::Evolve(Objects::This),
        )
        .with_text("Evolve (Whenever a creature you control enters, if that creature has greater power or toughness than this creature, put a +1/+1 counter on this creature.)")
    }
}

impl Trigger {
    /// "Whenever this creature evolves" (rule 702.100d).
    pub fn evolves() -> Trigger {
        Trigger::On(
            EventFilter::new(EventKind::Evolved)
                .with(EventPredicate::Object(ObjectFilter::attached_self())),
        )
    }
}
