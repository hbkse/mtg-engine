use crate::ids::SNOWFIELD_SINKHOLE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::mana::ManaType::{Black, White};

// Snowfield Sinkhole: ({T}: Add {W} or {B}.)
// This land enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::land(SNOWFIELD_SINKHOLE, "Snowfield Sinkhole")
        .with_supertype(Supertype::Snow)
        .with_subtypes(&["Plains", "Swamp"])
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[White, Black]))
}
