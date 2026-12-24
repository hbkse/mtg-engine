use crate::helpers::*;
use crate::ids::BLOSSOMING_SANDS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

pub fn card() -> CardDefinition {
    gain_land(BLOSSOMING_SANDS, "Blossoming Sands", [Green, White])
}
