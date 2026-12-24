use crate::helpers::*;
use crate::ids::THORNWOOD_FALLS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

pub fn card() -> CardDefinition {
    gain_land(THORNWOOD_FALLS, "Thornwood Falls", [Green, Blue])
}
