use crate::ids::RIGHTEOUS_AVENGERS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Righteous Avengers: Plainswalk
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIGHTEOUS_AVENGERS,
        "Righteous Avengers",
        "{4}{W}",
        &["Human", "Soldier"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Plainswalk])
}
