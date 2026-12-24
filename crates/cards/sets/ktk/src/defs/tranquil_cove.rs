use crate::helpers::*;
use crate::ids::TRANQUIL_COVE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

pub fn card() -> CardDefinition {
    gain_land(TRANQUIL_COVE, "Tranquil Cove", [White, Blue])
}
