use crate::ids::ORDINARY_BEAR;
use mtg_engine_core::card::CardDefinition;

// Ordinary Bear: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ORDINARY_BEAR, "Ordinary Bear", "{3}{G}", &["Bear"], 4, 5)
}
