use crate::ids::GNARLED_MASS;
use mtg_engine_core::card::CardDefinition;

// Gnarled Mass: (no text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(GNARLED_MASS, "Gnarled Mass", "{1}{G}{G}", &["Spirit"], 3, 3)
}
