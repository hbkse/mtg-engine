use crate::ids::LUMENGRID_GARGOYLE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};

// Lumengrid Gargoyle: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LUMENGRID_GARGOYLE,
        "Lumengrid Gargoyle",
        "{6}",
        &["Gargoyle"],
        4,
        4,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
}
