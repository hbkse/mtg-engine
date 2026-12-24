use crate::ids::PROGENITOR_EXARCH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Progenitor Exarch: When this creature enters, incubate 3 X times. (To incubate 3, create an Incubator token with three +1/+1 counters on it and "{2}: Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)
// {T}: Transform target Incubator token you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROGENITOR_EXARCH,
        "Progenitor Exarch",
        "{X}{X}{W}",
        &["Phyrexian", "Cat", "Cleric"],
        1,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::Repeat {
            // Rule 107.3m: the X paid to cast it.
            times: Amount::Quantity {
                of: Objects::This,
                what: Quantity::ValueOfX,
            },
            effect: Box::new(Effect::incubate(Amount::Fixed(3))),
        })
        .with_text("When this creature enters, incubate 3 X times."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .subtype("Incubator")
                    .token(true)
                    .you_control(),
            )],
            Effect::Transform(Objects::Target(0)),
        )
        .with_text("{T}: Transform target Incubator token you control."),
    )
}
