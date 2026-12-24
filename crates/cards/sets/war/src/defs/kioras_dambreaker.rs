use crate::ids::KIORAS_DAMBREAKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Kiora's Dambreaker: When this creature enters, proliferate.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KIORAS_DAMBREAKER,
        "Kiora's Dambreaker",
        "{5}{U}",
        &["Leviathan"],
        5,
        6,
    )
    .with_ability(
        Ability::when_enters(Effect::Proliferate)
            .with_text("When this creature enters, proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)"),
    )
}
