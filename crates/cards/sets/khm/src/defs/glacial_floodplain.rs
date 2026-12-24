use crate::ids::GLACIAL_FLOODPLAIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::mana::ManaType::{Blue, White};

// Glacial Floodplain: ({T}: Add {W} or {U}.)
// This land enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::land(GLACIAL_FLOODPLAIN, "Glacial Floodplain")
        .with_supertype(Supertype::Snow)
        .with_subtypes(&["Plains", "Island"])
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[White, Blue]))
}
