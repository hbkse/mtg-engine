use crate::ids::TURTLE_SEALS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Turtle-Seals: Vigilance (Attacking doesn't cause this creature to tap.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TURTLE_SEALS,
        "Turtle-Seals",
        "{3}{U}",
        &["Turtle", "Seal"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Vigilance])
}
