use crate::ids::ARCANE_SANCTUM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Black, Blue, White};

// Arcane Sanctum: This land enters tapped.
// {T}: Add {W}, {U}, or {B}.
pub fn card() -> CardDefinition {
    CardDefinition::land(ARCANE_SANCTUM, "Arcane Sanctum")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[White, Blue, Black]))
}
