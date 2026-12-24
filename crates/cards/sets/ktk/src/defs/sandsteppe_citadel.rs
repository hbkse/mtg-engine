use crate::ids::SANDSTEPPE_CITADEL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Black, Green, White};

// Sandsteppe Citadel: This land enters tapped.
// {T}: Add {W}, {B}, or {G}.
pub fn card() -> CardDefinition {
    CardDefinition::land(SANDSTEPPE_CITADEL, "Sandsteppe Citadel")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[White, Black, Green]))
}
