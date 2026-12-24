use crate::ids::FOREST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

pub fn card() -> CardDefinition {
    CardDefinition::basic_land(FOREST, "Forest", ManaType::Green)
}
