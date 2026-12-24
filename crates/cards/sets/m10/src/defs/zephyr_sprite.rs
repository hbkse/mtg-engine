use crate::ids::ZEPHYR_SPRITE;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Zephyr Sprite: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZEPHYR_SPRITE, "Zephyr Sprite", "{U}", &["Faerie"], 1, 1)
        .with_keywords(&[Flying])
}
