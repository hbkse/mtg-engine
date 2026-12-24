use crate::ids::AEGIS_TURTLE;
use mtg_engine_core::card::CardDefinition;

// Aegis Turtle: vanilla 0/5.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AEGIS_TURTLE, "Aegis Turtle", "{U}", &["Turtle"], 0, 5)
}
