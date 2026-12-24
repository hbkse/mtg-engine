use crate::ids::WOODED_RIDGELINE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Wooded Ridgeline: ({T}: Add {R} or {G}.)
// This land enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::land(WOODED_RIDGELINE, "Wooded Ridgeline")
        .with_subtypes(&["Mountain", "Forest"])
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[Red, Green]))
}
