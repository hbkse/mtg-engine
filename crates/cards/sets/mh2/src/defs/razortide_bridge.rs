use crate::ids::RAZORTIDE_BRIDGE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::ManaType::*;

// Razortide Bridge: This land enters tapped.
// Indestructible
// {T}: Add {W} or {U}.
pub fn card() -> CardDefinition {
    CardDefinition::land(RAZORTIDE_BRIDGE, "Razortide Bridge")
        .also_type(CardType::Artifact)
        .with_ability(Ability::enters_tapped())
        .with_keywords(&[Keyword::Indestructible])
        .with_ability(Ability::tap_for_mana_of_choice(&[White, Blue]))
}
