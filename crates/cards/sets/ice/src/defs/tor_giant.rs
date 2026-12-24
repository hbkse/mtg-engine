use crate::ids::TOR_GIANT;
use mtg_engine_core::card::CardDefinition;

// Tor Giant: (no text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(TOR_GIANT, "Tor Giant", "{3}{R}", &["Giant"], 3, 3)
}
