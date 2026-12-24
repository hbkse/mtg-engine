use crate::ids::ANCIENT_CARP;

use mtg_engine_core::card::*;

// Ancient Carp:
pub fn card() -> CardDefinition {
    CardDefinition::creature(ANCIENT_CARP, "Ancient Carp", "{4}{U}", &["Fish"], 2, 5)
}
