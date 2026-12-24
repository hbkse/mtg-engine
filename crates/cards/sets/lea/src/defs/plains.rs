use crate::ids::PLAINS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

pub fn card() -> CardDefinition {
    CardDefinition::basic_land(PLAINS, "Plains", ManaType::White)
}
