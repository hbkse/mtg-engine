use crate::helpers::*;
use crate::ids::WIND_SCARRED_CRAG;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

pub fn card() -> CardDefinition {
    gain_land(WIND_SCARRED_CRAG, "Wind-Scarred Crag", [Red, White])
}
