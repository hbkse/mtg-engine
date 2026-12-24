use crate::ids::SEACOAST_DRAKE;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Seacoast Drake: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(SEACOAST_DRAKE, "Seacoast Drake", "{1}{U}", &["Drake"], 1, 3)
        .with_keywords(&[Flying])
}
