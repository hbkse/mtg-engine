use crate::ids::COBBLEBRUTE;
use mtg_engine_core::card::CardDefinition;

// Cobblebrute: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(COBBLEBRUTE, "Cobblebrute", "{3}{R}", &["Elemental"], 5, 2)
}
