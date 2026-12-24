use crate::ids::IDYLLIC_BEACHFRONT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Idyllic Beachfront: ({T}: Add {W} or {U}.)
// This land enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::land(IDYLLIC_BEACHFRONT, "Idyllic Beachfront")
        .with_subtypes(&["Plains", "Island"])
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[White, Blue]))
}
