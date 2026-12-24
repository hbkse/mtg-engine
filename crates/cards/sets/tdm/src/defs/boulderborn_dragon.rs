use crate::ids::BOULDERBORN_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Boulderborn Dragon: Flying, vigilance
// Whenever this creature attacks, surveil 1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOULDERBORN_DRAGON,
        "Boulderborn Dragon",
        "{5}",
        &["Dragon"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(
        Ability::when_attacks(Effect::surveil(1))
            .with_text("Whenever this creature attacks, surveil 1."),
    )
}
