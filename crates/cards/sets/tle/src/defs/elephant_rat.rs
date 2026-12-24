use crate::ids::ELEPHANT_RAT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Elephant-Rat: Menace (This creature can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELEPHANT_RAT,
        "Elephant-Rat",
        "{1}{B}",
        &["Elephant", "Rat"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Menace])
}
