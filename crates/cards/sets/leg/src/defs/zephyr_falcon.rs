use crate::ids::ZEPHYR_FALCON;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Zephyr Falcon: Flying, vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZEPHYR_FALCON, "Zephyr Falcon", "{1}{U}", &["Bird"], 1, 1)
        .with_keywords(&[Flying, Vigilance])
}
