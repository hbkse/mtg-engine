use crate::ids::ALPINE_MEADOW;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::mana::ManaType::{Red, White};

// Alpine Meadow: ({T}: Add {R} or {W}.)
// This land enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::land(ALPINE_MEADOW, "Alpine Meadow")
        .with_supertype(Supertype::Snow)
        .with_subtypes(&["Mountain", "Plains"])
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[Red, White]))
}
