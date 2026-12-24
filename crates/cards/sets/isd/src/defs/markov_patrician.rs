use crate::ids::MARKOV_PATRICIAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Markov Patrician: Lifelink (Damage dealt by this creature also causes you to gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARKOV_PATRICIAN,
        "Markov Patrician",
        "{2}{B}",
        &["Vampire"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Lifelink])
}
