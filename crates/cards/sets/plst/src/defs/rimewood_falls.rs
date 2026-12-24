use crate::ids::RIMEWOOD_FALLS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::mana::ManaType::{Blue, Green};

// Rimewood Falls: ({T}: Add {G} or {U}.)
// This land enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::land(RIMEWOOD_FALLS, "Rimewood Falls")
        .with_supertype(Supertype::Snow)
        .with_subtypes(&["Forest", "Island"])
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[Green, Blue]))
}
