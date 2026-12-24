use crate::ids::HAUNTED_MIRE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Haunted Mire: ({T}: Add {B} or {G}.)
// This land enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::land(HAUNTED_MIRE, "Haunted Mire")
        .with_subtypes(&["Swamp", "Forest"])
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[Black, Green]))
}
