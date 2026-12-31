use crate::helpers::*;
use crate::ids::SCREECHING_SOULBREAKER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Screeching Soulbreaker: Flying Whenever this creature attacks, it deals 1 damage to each opponent and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCREECHING_SOULBREAKER,
        "Screeching Soulbreaker",
        "{2}{B}",
        &["Siren", "Bard"],
        1,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::when_attacks(ping_each_opponent_and_gain()).with_text(
        "Whenever this creature attacks, it deals 1 damage to each opponent and you gain 1 life.",
    ))
}
