use crate::ids::TRANQUIL_EXPANSE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Tranquil Expanse: This land enters tapped.
// {T}: Add {G} or {W}.
pub fn card() -> CardDefinition {
    CardDefinition::land(TRANQUIL_EXPANSE, "Tranquil Expanse")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[Green, White]))
}
