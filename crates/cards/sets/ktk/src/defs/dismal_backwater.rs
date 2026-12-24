use crate::helpers::*;
use crate::ids::DISMAL_BACKWATER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

pub fn card() -> CardDefinition {
    gain_land(DISMAL_BACKWATER, "Dismal Backwater", [Blue, Black])
}
