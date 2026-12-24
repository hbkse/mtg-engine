use crate::ids::RUSTWING_FALCON;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Rustwing Falcon: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(RUSTWING_FALCON, "Rustwing Falcon", "{W}", &["Bird"], 1, 2)
        .with_keywords(&[Flying])
}
