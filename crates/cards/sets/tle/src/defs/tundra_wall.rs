use crate::ids::TUNDRA_WALL;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Tundra Wall: Defender (This creature can't attack.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(TUNDRA_WALL, "Tundra Wall", "{1}{W}", &["Wall"], 0, 4)
        .with_keywords(&[Keyword::Defender])
}
