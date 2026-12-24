use crate::ids::UNDERGROUND_SEA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Underground Sea: ({T}: Add {U} or {B}.)
pub fn card() -> CardDefinition {
    CardDefinition::land(UNDERGROUND_SEA, "Underground Sea")
        .with_subtypes(&["Island", "Swamp"])
        .with_ability(Ability::tap_for_mana_of_choice(&[Blue, Black]))
}
