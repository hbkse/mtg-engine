use crate::ids::GOLIATH_SPHINX;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Goliath Sphinx: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOLIATH_SPHINX,
        "Goliath Sphinx",
        "{5}{U}{U}",
        &["Sphinx"],
        8,
        7,
    )
    .with_keywords(&[Keyword::Flying])
}
