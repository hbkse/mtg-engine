use crate::ids::VOLCANIC_ISLAND;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Volcanic Island: ({T}: Add {U} or {R}.)
pub fn card() -> CardDefinition {
    CardDefinition::land(VOLCANIC_ISLAND, "Volcanic Island")
        .with_subtypes(&["Island", "Mountain"])
        .with_ability(Ability::tap_for_mana_of_choice(&[Blue, Red]))
}
