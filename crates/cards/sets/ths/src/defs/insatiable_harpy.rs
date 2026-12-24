use crate::ids::INSATIABLE_HARPY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Insatiable Harpy: Flying, lifelink
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INSATIABLE_HARPY,
        "Insatiable Harpy",
        "{2}{B}{B}",
        &["Harpy"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
}
