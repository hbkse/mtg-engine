use crate::ids::RECONSTRUCTED_THOPTER;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::{CardDefinition, CardType};

// Reconstructed Thopter: Flying
// Unearth {2} ({2}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RECONSTRUCTED_THOPTER,
        "Reconstructed Thopter",
        "{3}",
        &["Thopter"],
        2,
        1,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Flying])
    .with_ability(Ability::unearth("{2}"))
}
