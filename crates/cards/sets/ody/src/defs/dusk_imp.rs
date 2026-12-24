use crate::ids::DUSK_IMP;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Dusk Imp: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(DUSK_IMP, "Dusk Imp", "{2}{B}", &["Imp"], 2, 1)
        .with_keywords(&[Flying])
}
