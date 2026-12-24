use crate::ids::SPINED_THOPTER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};

// Spined Thopter: ({U/P} can be paid with either {U} or 2 life.)
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPINED_THOPTER,
        "Spined Thopter",
        "{2}{U/P}",
        &["Phyrexian", "Thopter"],
        2,
        1,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
}
