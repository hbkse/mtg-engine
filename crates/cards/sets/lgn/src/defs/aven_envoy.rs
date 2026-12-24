use crate::ids::AVEN_ENVOY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Aven Envoy: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(AVEN_ENVOY, "Aven Envoy", "{U}", &["Bird", "Soldier"], 0, 2)
        .with_keywords(&[Keyword::Flying])
}
