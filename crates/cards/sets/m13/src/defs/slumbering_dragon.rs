use crate::ids::SLUMBERING_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Slumbering Dragon: Flying
// This creature can't attack or block unless it has five or more +1/+1 counters on it.
// Whenever a creature attacks you or a planeswalker you control, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLUMBERING_DRAGON,
        "Slumbering Dragon",
        "{R}",
        &["Dragon"],
        3,
        3,
    )
    .with_keywords(&[Flying])
    // Rules 508.1c, 509.1b: a restriction while it has fewer than five.
    .with_ability(Ability::as_long_as(
        Condition::Not(Box::new(Condition::AmountAtLeast {
            amount: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Counters(CounterKind::PlusOnePlusOne),
            },
            n: 5,
        })),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantAttackOrBlock,
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::creature().attacking_you_or_your_planeswalker()),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever a creature attacks you or a planeswalker you control, put a +1/+1 counter on this creature."),
    )
}
