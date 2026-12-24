use crate::ids::SUNLIT_MARSH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Sunlit Marsh: ({T}: Add {W} or {B}.)
// This land enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::land(SUNLIT_MARSH, "Sunlit Marsh")
        .with_subtypes(&["Plains", "Swamp"])
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[White, Black]))
}
