use crate::ids::ARCTIC_TREELINE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::mana::ManaType::{Green, White};

// Arctic Treeline: ({T}: Add {G} or {W}.)
// This land enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::land(ARCTIC_TREELINE, "Arctic Treeline")
        .with_supertype(Supertype::Snow)
        .with_subtypes(&["Forest", "Plains"])
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[Green, White]))
}
