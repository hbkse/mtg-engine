use crate::ids::MISTVAULT_BRIDGE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::ManaType::*;

// Mistvault Bridge: This land enters tapped.
// Indestructible
// {T}: Add {U} or {B}.
pub fn card() -> CardDefinition {
    CardDefinition::land(MISTVAULT_BRIDGE, "Mistvault Bridge")
        .also_type(CardType::Artifact)
        .with_ability(Ability::enters_tapped())
        .with_keywords(&[Keyword::Indestructible])
        .with_ability(Ability::tap_for_mana_of_choice(&[Blue, Black]))
}
