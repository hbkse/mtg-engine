use crate::ids::FOREST_BEAR;
use mtg_engine_core::card::CardDefinition;

// Forest Bear: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(FOREST_BEAR, "Forest Bear", "{1}{G}", &["Bear"], 2, 2)
}
