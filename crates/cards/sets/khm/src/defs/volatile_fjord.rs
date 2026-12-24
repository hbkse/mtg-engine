use crate::ids::VOLATILE_FJORD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::mana::ManaType::{Blue, Red};

// Volatile Fjord: ({T}: Add {U} or {R}.)
// This land enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::land(VOLATILE_FJORD, "Volatile Fjord")
        .with_supertype(Supertype::Snow)
        .with_subtypes(&["Island", "Mountain"])
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[Blue, Red]))
}
