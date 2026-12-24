use crate::helpers::*;
use crate::ids::SWIFTWATER_CLIFFS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

pub fn card() -> CardDefinition {
    gain_land(SWIFTWATER_CLIFFS, "Swiftwater Cliffs", [Blue, Red])
}
