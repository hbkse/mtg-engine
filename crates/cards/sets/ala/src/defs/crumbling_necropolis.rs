use crate::ids::CRUMBLING_NECROPOLIS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Black, Blue, Red};

// Crumbling Necropolis: This land enters tapped.
// {T}: Add {U}, {B}, or {R}.
pub fn card() -> CardDefinition {
    CardDefinition::land(CRUMBLING_NECROPOLIS, "Crumbling Necropolis")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[Blue, Black, Red]))
}
