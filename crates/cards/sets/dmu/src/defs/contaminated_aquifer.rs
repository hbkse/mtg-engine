use crate::ids::CONTAMINATED_AQUIFER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Contaminated Aquifer: ({T}: Add {U} or {B}.)
// This land enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::land(CONTAMINATED_AQUIFER, "Contaminated Aquifer")
        .with_subtypes(&["Island", "Swamp"])
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[Blue, Black]))
}
