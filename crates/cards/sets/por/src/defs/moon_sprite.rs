use crate::ids::MOON_SPRITE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Moon Sprite: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(MOON_SPRITE, "Moon Sprite", "{1}{G}", &["Faerie"], 1, 1)
        .with_keywords(&[Keyword::Flying])
}
