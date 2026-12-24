use crate::ids::TAIGA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Taiga: ({T}: Add {R} or {G}.)
pub fn card() -> CardDefinition {
    CardDefinition::land(TAIGA, "Taiga")
        .with_subtypes(&["Mountain", "Forest"])
        .with_ability(Ability::tap_for_mana_of_choice(&[Red, Green]))
}
