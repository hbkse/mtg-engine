use crate::ids::CARNIVOROUS_PLANT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Carnivorous Plant: Defender
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CARNIVOROUS_PLANT,
        "Carnivorous Plant",
        "{3}{G}",
        &["Plant", "Wall"],
        4,
        5,
    )
    .with_keywords(&[Keyword::Defender])
}
