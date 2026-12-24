use crate::ids::ICE_TUNNEL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::mana::ManaType::{Black, Blue};

// Ice Tunnel: ({T}: Add {U} or {B}.)
// This land enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::land(ICE_TUNNEL, "Ice Tunnel")
        .with_supertype(Supertype::Snow)
        .with_subtypes(&["Island", "Swamp"])
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[Blue, Black]))
}
