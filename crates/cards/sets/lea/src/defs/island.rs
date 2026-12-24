use crate::ids::ISLAND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

pub fn card() -> CardDefinition {
    CardDefinition::basic_land(ISLAND, "Island", ManaType::Blue)
}
