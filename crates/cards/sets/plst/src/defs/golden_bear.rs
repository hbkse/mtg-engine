use crate::ids::GOLDEN_BEAR;
use mtg_engine_core::card::CardDefinition;

// Golden Bear: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(GOLDEN_BEAR, "Golden Bear", "{3}{G}", &["Bear"], 4, 3)
}
