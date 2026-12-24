use crate::ids::URBORG_VOLCANO;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Urborg Volcano: This land enters tapped.
// {T}: Add {B} or {R}.
pub fn card() -> CardDefinition {
    CardDefinition::land(URBORG_VOLCANO, "Urborg Volcano")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[Black, Red]))
}
