use crate::helpers::*;
use crate::ids::ELVISH_VATKEEPER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Elvish Vatkeeper: When this creature enters, incubate 2. (Create an Incubator token with two +1/+1 counters on it and "{2}: Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)
// {5}: Transform target Incubator token you control. Double the number of +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELVISH_VATKEEPER,
        "Elvish Vatkeeper",
        "{1}{B}{G}",
        &["Phyrexian", "Elf"],
        3,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::incubate(Amount::Fixed(2)))
            .with_text("When this creature enters, incubate 2."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{5}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .subtype("Incubator")
                    .token(true)
                    .you_control(),
            )],
            // Transform first, then double (it's a creature with the
            // counters by then).
            Effect::seq(vec![
                Effect::Transform(Objects::Target(0)),
                Effect::DoubleCounters {
                    on: Objects::Target(0),
                    counter: Some(CounterKind::PlusOnePlusOne),
                },
            ]),
        )
        .with_text("{5}: Transform target Incubator token you control. Double the number of +1/+1 counters on it."),
    )
}
