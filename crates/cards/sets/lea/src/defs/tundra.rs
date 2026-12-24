use crate::ids::TUNDRA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Tundra: ({T}: Add {W} or {U}.)
pub fn card() -> CardDefinition {
    CardDefinition::land(TUNDRA, "Tundra")
        .with_subtypes(&["Plains", "Island"])
        .with_ability(Ability::tap_for_mana_of_choice(&[White, Blue]))
}
