use crate::ids::TROPICAL_ISLAND;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Tropical Island: ({T}: Add {G} or {U}.)
pub fn card() -> CardDefinition {
    CardDefinition::land(TROPICAL_ISLAND, "Tropical Island")
        .with_subtypes(&["Forest", "Island"])
        .with_ability(Ability::tap_for_mana_of_choice(&[Green, Blue]))
}
