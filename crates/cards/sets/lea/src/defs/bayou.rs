use crate::ids::BAYOU;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Bayou: ({T}: Add {B} or {G}.)
pub fn card() -> CardDefinition {
    CardDefinition::land(BAYOU, "Bayou")
        .with_subtypes(&["Swamp", "Forest"])
        .with_ability(Ability::tap_for_mana_of_choice(&[Black, Green]))
}
