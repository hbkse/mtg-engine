use crate::ids::SPOTTED_GRIFFIN;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Spotted Griffin: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPOTTED_GRIFFIN,
        "Spotted Griffin",
        "{3}{W}",
        &["Griffin"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
}
