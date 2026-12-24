use crate::ids::BLADETUSK_BOAR;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Bladetusk Boar: Intimidate (This creature can't be blocked except by artifact creatures and/or creatures that share a color with it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(BLADETUSK_BOAR, "Bladetusk Boar", "{3}{R}", &["Boar"], 3, 2)
        .with_keywords(&[Keyword::Intimidate])
}
