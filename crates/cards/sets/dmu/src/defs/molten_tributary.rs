use crate::ids::MOLTEN_TRIBUTARY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Molten Tributary: ({T}: Add {U} or {R}.)
// This land enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::land(MOLTEN_TRIBUTARY, "Molten Tributary")
        .with_subtypes(&["Island", "Mountain"])
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[Blue, Red]))
}
