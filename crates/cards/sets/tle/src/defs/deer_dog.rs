use crate::ids::DEER_DOG;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Deer-Dog: First strike (This creature deals combat damage before creatures without first strike.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(DEER_DOG, "Deer-Dog", "{1}{R}", &["Elk", "Dog"], 1, 3)
        .with_keywords(&[Keyword::FirstStrike])
}
