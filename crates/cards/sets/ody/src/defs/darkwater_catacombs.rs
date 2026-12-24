use crate::helpers::*;
use crate::ids::DARKWATER_CATACOMBS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Darkwater Catacombs: {1}, {T}: Add {U}{B}.
pub fn card() -> CardDefinition {
    CardDefinition::land(DARKWATER_CATACOMBS, "Darkwater Catacombs")
        .with_ability(one_and_tap_for(ManaType::Blue, ManaType::Black))
}
