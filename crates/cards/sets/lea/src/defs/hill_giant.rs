use crate::ids::HILL_GIANT;
use mtg_engine_core::card::CardDefinition;

// Hill Giant: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(HILL_GIANT, "Hill Giant", "{3}{R}", &["Giant"], 3, 3)
}
