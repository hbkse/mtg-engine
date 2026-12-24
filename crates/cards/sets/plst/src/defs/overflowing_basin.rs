use crate::helpers::*;
use crate::ids::OVERFLOWING_BASIN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Overflowing Basin: {1}, {T}: Add {G}{U}.
pub fn card() -> CardDefinition {
    CardDefinition::land(OVERFLOWING_BASIN, "Overflowing Basin")
        .with_ability(one_and_tap_for(ManaType::Green, ManaType::Blue))
}
