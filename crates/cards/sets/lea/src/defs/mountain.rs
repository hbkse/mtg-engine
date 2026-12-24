use crate::ids::MOUNTAIN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

pub fn card() -> CardDefinition {
    CardDefinition::basic_land(MOUNTAIN, "Mountain", ManaType::Red)
}
