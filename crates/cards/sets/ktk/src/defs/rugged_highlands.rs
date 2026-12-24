use crate::helpers::*;
use crate::ids::RUGGED_HIGHLANDS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

pub fn card() -> CardDefinition {
    gain_land(RUGGED_HIGHLANDS, "Rugged Highlands", [Red, Green])
}
