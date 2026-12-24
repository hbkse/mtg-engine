use crate::ids::FETID_POOLS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::ManaType;

// Fetid Pools: ({T}: Add {U} or {B}.)
// This land enters tapped.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::land(FETID_POOLS, "Fetid Pools")
        .with_subtypes(&["Island", "Swamp"])
        .with_ability(Ability::tap_for_mana_of_choice(&[
            ManaType::Blue,
            ManaType::Black,
        ]))
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::cycling("{2}"))
}
