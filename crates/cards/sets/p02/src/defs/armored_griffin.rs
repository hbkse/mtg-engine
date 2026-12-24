use crate::ids::ARMORED_GRIFFIN;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Armored Griffin: Flying, vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARMORED_GRIFFIN,
        "Armored Griffin",
        "{3}{W}",
        &["Griffin"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
}
