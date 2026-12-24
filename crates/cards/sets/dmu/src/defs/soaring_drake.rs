use crate::ids::SOARING_DRAKE;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;

// Soaring Drake: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(SOARING_DRAKE, "Soaring Drake", "{2}{U}", &["Drake"], 2, 3)
        .with_keywords(&[Flying])
}
