use crate::ids::DEVILTHORN_FOX;
use mtg_engine_core::card::*;

// Devilthorn Fox:
pub fn card() -> CardDefinition {
    CardDefinition::creature(DEVILTHORN_FOX, "Devilthorn Fox", "{1}{W}", &["Fox"], 3, 1)
}
