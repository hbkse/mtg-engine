use crate::ids::MILLENNIAL_GARGOYLE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};

// Millennial Gargoyle: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MILLENNIAL_GARGOYLE,
        "Millennial Gargoyle",
        "{4}",
        &["Gargoyle"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
}
