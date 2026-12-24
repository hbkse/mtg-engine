use crate::ids::RIOT_DEVILS;
use mtg_engine_core::card::*;

// Riot Devils
pub fn card() -> CardDefinition {
    CardDefinition::creature(RIOT_DEVILS, "Riot Devils", "{2}{R}", &["Devil"], 2, 3)
}
