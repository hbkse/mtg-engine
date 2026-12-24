use crate::ids::SAVANNAH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Savannah: ({T}: Add {G} or {W}.)
pub fn card() -> CardDefinition {
    CardDefinition::land(SAVANNAH, "Savannah")
        .with_subtypes(&["Forest", "Plains"])
        .with_ability(Ability::tap_for_mana_of_choice(&[Green, White]))
}
