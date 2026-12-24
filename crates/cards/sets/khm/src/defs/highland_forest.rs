use crate::ids::HIGHLAND_FOREST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::mana::ManaType::{Green, Red};

// Highland Forest: ({T}: Add {R} or {G}.)
// This land enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::land(HIGHLAND_FOREST, "Highland Forest")
        .with_supertype(Supertype::Snow)
        .with_subtypes(&["Mountain", "Forest"])
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[Red, Green]))
}
