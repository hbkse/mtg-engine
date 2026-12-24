use crate::ids::CURIO_VENDOR;
use mtg_engine_core::card::CardDefinition;

// Curio Vendor:
pub fn card() -> CardDefinition {
    CardDefinition::creature(CURIO_VENDOR, "Curio Vendor", "{1}{U}", &["Vedalken"], 2, 1)
}
