use crate::ids::INFECTED_DEFECTOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};

// Infected Defector: When this creature dies, incubate 3. (Create an Incubator token with three +1/+1 counters on it and "{2}: Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INFECTED_DEFECTOR,
        "Infected Defector",
        "{4}{W}",
        &["Phyrexian", "Knight"],
        4,
        3,
    )
    .with_ability(
        Ability::when_dies(Effect::incubate(Amount::Fixed(3)))
            .with_text("When this creature dies, incubate 3."),
    )
}
