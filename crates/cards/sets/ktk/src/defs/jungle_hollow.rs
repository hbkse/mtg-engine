use crate::helpers::*;
use crate::ids::JUNGLE_HOLLOW;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

pub fn card() -> CardDefinition {
    gain_land(JUNGLE_HOLLOW, "Jungle Hollow", [Black, Green])
}
