use crate::ids::DJINN_OF_THE_LAMP;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Djinn of the Lamp: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DJINN_OF_THE_LAMP,
        "Djinn of the Lamp",
        "{5}{U}{U}",
        &["Djinn"],
        5,
        6,
    )
    .with_keywords(&[Keyword::Flying])
}
