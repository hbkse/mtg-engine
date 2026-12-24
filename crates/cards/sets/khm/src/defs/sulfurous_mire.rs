use crate::ids::SULFUROUS_MIRE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::mana::ManaType::{Black, Red};

// Sulfurous Mire: ({T}: Add {B} or {R}.)
// This land enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::land(SULFUROUS_MIRE, "Sulfurous Mire")
        .with_supertype(Supertype::Snow)
        .with_subtypes(&["Swamp", "Mountain"])
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[Black, Red]))
}
