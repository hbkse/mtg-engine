use crate::ids::SACRED_PEAKS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Sacred Peaks: ({T}: Add {R} or {W}.)
// This land enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::land(SACRED_PEAKS, "Sacred Peaks")
        .with_subtypes(&["Mountain", "Plains"])
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[Red, White]))
}
