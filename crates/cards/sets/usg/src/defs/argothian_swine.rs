use crate::ids::ARGOTHIAN_SWINE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Argothian Swine: Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARGOTHIAN_SWINE,
        "Argothian Swine",
        "{3}{G}",
        &["Boar"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Trample])
}
