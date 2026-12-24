use crate::ids::THUNDERING_TANADON;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};

// Thundering Tanadon: ({G/P} can be paid with either {G} or 2 life.)
// Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THUNDERING_TANADON,
        "Thundering Tanadon",
        "{4}{G/P}{G/P}",
        &["Phyrexian", "Beast"],
        5,
        4,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Trample])
}
