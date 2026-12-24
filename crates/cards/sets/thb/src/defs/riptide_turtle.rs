use crate::ids::RIPTIDE_TURTLE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Riptide Turtle: Flash
// Defender
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIPTIDE_TURTLE,
        "Riptide Turtle",
        "{1}{U}",
        &["Turtle"],
        0,
        5,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Defender])
}
