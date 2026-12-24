use crate::ids::TANGLED_ISLET;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Tangled Islet: ({T}: Add {G} or {U}.)
// This land enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::land(TANGLED_ISLET, "Tangled Islet")
        .with_subtypes(&["Forest", "Island"])
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[Green, Blue]))
}
