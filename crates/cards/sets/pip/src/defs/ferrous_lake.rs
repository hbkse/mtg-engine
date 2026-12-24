use crate::helpers::*;
use crate::ids::FERROUS_LAKE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Ferrous Lake: {1}, {T}: Add {U}{R}.
pub fn card() -> CardDefinition {
    CardDefinition::land(FERROUS_LAKE, "Ferrous Lake")
        .with_ability(one_and_tap_for(ManaType::Blue, ManaType::Red))
}
