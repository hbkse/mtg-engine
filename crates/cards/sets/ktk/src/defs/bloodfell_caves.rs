use crate::helpers::*;
use crate::ids::BLOODFELL_CAVES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

pub fn card() -> CardDefinition {
    gain_land(BLOODFELL_CAVES, "Bloodfell Caves", [Black, Red])
}
