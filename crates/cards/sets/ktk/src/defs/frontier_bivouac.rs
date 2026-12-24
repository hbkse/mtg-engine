use crate::ids::FRONTIER_BIVOUAC;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Blue, Green, Red};

// Frontier Bivouac: This land enters tapped.
// {T}: Add {G}, {U}, or {R}.
pub fn card() -> CardDefinition {
    CardDefinition::land(FRONTIER_BIVOUAC, "Frontier Bivouac")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[Green, Blue, Red]))
}
