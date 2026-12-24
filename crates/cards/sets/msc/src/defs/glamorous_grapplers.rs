use crate::ids::GLAMOROUS_GRAPPLERS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Glamorous Grapplers: Menace (This creature can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLAMOROUS_GRAPPLERS,
        "Glamorous Grapplers",
        "{3}{B}",
        &["Human", "Performer", "Villain"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Menace])
}
