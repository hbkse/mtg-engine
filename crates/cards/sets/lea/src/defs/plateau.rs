use crate::ids::PLATEAU;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Plateau: ({T}: Add {R} or {W}.)
pub fn card() -> CardDefinition {
    CardDefinition::land(PLATEAU, "Plateau")
        .with_subtypes(&["Mountain", "Plains"])
        .with_ability(Ability::tap_for_mana_of_choice(&[Red, White]))
}
