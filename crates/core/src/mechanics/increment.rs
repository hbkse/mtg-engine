//! Increment (rule 702.191): a triggered ability, built from
//! `Trigger::casts`, an intervening "if" comparing the mana spent to cast
//! the spell (`Quantity::ManaSpentToCast`, rule 601.2h) with this
//! creature's power and toughness, and a +1/+1 counter; nothing in the
//! engine knows about it. Rule 702.191b: each instance is its own ability,
//! so each triggers separately.

use crate::ability::{Ability, Trigger, Who};
use crate::card::CardType;
use crate::effect::{Amount, Condition, Effect, Objects, Quantity};
use crate::target::ObjectFilter;

impl Ability {
    /// Increment (rule 702.191a): "Whenever you cast a spell, if this
    /// permanent is a creature and the amount of mana spent to cast that spell
    /// is greater than this creature's power or this creature's toughness, put
    /// a +1/+1 counter on this creature." The condition is checked as it
    /// triggers and again as it resolves (603.4).
    pub fn increment() -> Ability {
        let spent = || Amount::Quantity {
            of: Objects::Triggering,
            what: Quantity::ManaSpentToCast,
        };
        let exceeds = |what: Quantity| Condition::AmountAtLeast {
            amount: Amount::Minus(
                Box::new(spent()),
                Box::new(Amount::Quantity {
                    of: Objects::This,
                    what,
                }),
            ),
            n: 1,
        };
        Self::triggered_if(
            Trigger::casts(Who::You, ObjectFilter::spell()),
            Condition::All(vec![
                Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::attached_self().with_type(CardType::Creature),
                },
                Condition::Any(vec![exceeds(Quantity::Power), exceeds(Quantity::Toughness)]),
            ]),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Increment (Whenever you cast a spell, if the amount of mana you spent is greater than this creature's power or toughness, put a +1/+1 counter on this creature.)")
    }
}
