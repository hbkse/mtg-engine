use crate::ids::DARKSTEEL_CITADEL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::ManaType::Colorless;

// Darksteel Citadel: Indestructible
// {T}: Add {C}.
pub fn card() -> CardDefinition {
    CardDefinition::land(DARKSTEEL_CITADEL, "Darksteel Citadel")
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Indestructible])
        .with_ability(Ability::tap_for_mana(Colorless))
}
