use crate::ids::STONE_QUARRY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Stone Quarry: This land enters tapped.
// {T}: Add {R} or {W}.
pub fn card() -> CardDefinition {
    CardDefinition::land(STONE_QUARRY, "Stone Quarry")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[Red, White]))
}
