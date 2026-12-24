use crate::ids::SALT_MARSH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Salt Marsh: This land enters tapped.
// {T}: Add {U} or {B}.
pub fn card() -> CardDefinition {
    CardDefinition::land(SALT_MARSH, "Salt Marsh")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[Blue, Black]))
}
