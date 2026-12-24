use crate::ids::SQUIRRELANOIDS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Squirrelanoids: Deathtouch
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SQUIRRELANOIDS,
        "Squirrelanoids",
        "{B}",
        &["Squirrel", "Mutant"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Deathtouch])
}
