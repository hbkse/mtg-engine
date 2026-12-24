use crate::ids::STEEL_WALL;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;

// Steel Wall: Defender (This creature can't attack.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(STEEL_WALL, "Steel Wall", "{1}", &["Wall"], 0, 4)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Defender])
}
