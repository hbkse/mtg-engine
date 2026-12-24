use crate::ids::NETTLE_SWINE;
use mtg_engine_core::card::*;

// Nettle Swine
pub fn card() -> CardDefinition {
    CardDefinition::creature(NETTLE_SWINE, "Nettle Swine", "{3}{G}", &["Boar"], 4, 3)
}
