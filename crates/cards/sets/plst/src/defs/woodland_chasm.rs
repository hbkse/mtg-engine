use crate::ids::WOODLAND_CHASM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::mana::ManaType::{Black, Green};

// Woodland Chasm: ({T}: Add {B} or {G}.)
// This land enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::land(WOODLAND_CHASM, "Woodland Chasm")
        .with_supertype(Supertype::Snow)
        .with_subtypes(&["Swamp", "Forest"])
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[Black, Green]))
}
