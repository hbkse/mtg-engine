use crate::helpers::*;
use crate::ids::SCOURED_BARRENS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

pub fn card() -> CardDefinition {
    gain_land(SCOURED_BARRENS, "Scoured Barrens", [White, Black])
}
