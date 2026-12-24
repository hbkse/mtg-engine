use crate::ids::BADLANDS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Badlands: ({T}: Add {B} or {R}.)
pub fn card() -> CardDefinition {
    CardDefinition::land(BADLANDS, "Badlands")
        .with_subtypes(&["Swamp", "Mountain"])
        .with_ability(Ability::tap_for_mana_of_choice(&[Black, Red]))
}
