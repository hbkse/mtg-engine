use crate::ids::SCRUBLAND;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Scrubland: ({T}: Add {W} or {B}.)
pub fn card() -> CardDefinition {
    CardDefinition::land(SCRUBLAND, "Scrubland")
        .with_subtypes(&["Plains", "Swamp"])
        .with_ability(Ability::tap_for_mana_of_choice(&[White, Black]))
}
