use crate::ids::SILVERBLUFF_BRIDGE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::ManaType::*;

// Silverbluff Bridge: This land enters tapped.
// Indestructible
// {T}: Add {U} or {R}.
pub fn card() -> CardDefinition {
    CardDefinition::land(SILVERBLUFF_BRIDGE, "Silverbluff Bridge")
        .also_type(CardType::Artifact)
        .with_ability(Ability::enters_tapped())
        .with_keywords(&[Keyword::Indestructible])
        .with_ability(Ability::tap_for_mana_of_choice(&[Blue, Red]))
}
