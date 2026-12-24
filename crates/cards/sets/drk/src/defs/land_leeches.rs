use crate::ids::LAND_LEECHES;
use mtg_engine_core::ability::Keyword::FirstStrike;
use mtg_engine_core::card::CardDefinition;

// Land Leeches: First strike
pub fn card() -> CardDefinition {
    CardDefinition::creature(LAND_LEECHES, "Land Leeches", "{1}{G}{G}", &["Leech"], 2, 2)
        .with_keywords(&[FirstStrike])
}
