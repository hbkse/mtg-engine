use crate::ids::RUSTVALE_BRIDGE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::ManaType::*;

// Rustvale Bridge: This land enters tapped.
// Indestructible
// {T}: Add {R} or {W}.
pub fn card() -> CardDefinition {
    CardDefinition::land(RUSTVALE_BRIDGE, "Rustvale Bridge")
        .also_type(CardType::Artifact)
        .with_ability(Ability::enters_tapped())
        .with_keywords(&[Keyword::Indestructible])
        .with_ability(Ability::tap_for_mana_of_choice(&[Red, White]))
}
