use crate::ids::SILVERCLAW_GRIFFIN;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Silverclaw Griffin: Flying, first strike
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILVERCLAW_GRIFFIN,
        "Silverclaw Griffin",
        "{3}{W}{W}",
        &["Griffin"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flying, Keyword::FirstStrike])
}
