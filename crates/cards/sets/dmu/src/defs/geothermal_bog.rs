use crate::ids::GEOTHERMAL_BOG;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Geothermal Bog: ({T}: Add {B} or {R}.)
// This land enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::land(GEOTHERMAL_BOG, "Geothermal Bog")
        .with_subtypes(&["Swamp", "Mountain"])
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[Black, Red]))
}
