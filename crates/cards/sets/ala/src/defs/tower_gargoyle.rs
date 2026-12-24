use crate::ids::TOWER_GARGOYLE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};

// Tower Gargoyle: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOWER_GARGOYLE,
        "Tower Gargoyle",
        "{1}{W}{U}{B}",
        &["Gargoyle"],
        4,
        4,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
}
