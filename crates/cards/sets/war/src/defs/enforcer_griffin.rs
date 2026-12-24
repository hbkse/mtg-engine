use crate::ids::ENFORCER_GRIFFIN;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Enforcer Griffin: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ENFORCER_GRIFFIN,
        "Enforcer Griffin",
        "{4}{W}",
        &["Griffin"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Flying])
}
