use crate::ids::RADIANT_GROVE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Radiant Grove: ({T}: Add {G} or {W}.)
// This land enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::land(RADIANT_GROVE, "Radiant Grove")
        .with_subtypes(&["Forest", "Plains"])
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[Green, White]))
}
