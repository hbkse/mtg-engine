use crate::ids::TENEMENT_CRASHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Tenement Crasher: Haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TENEMENT_CRASHER,
        "Tenement Crasher",
        "{5}{R}",
        &["Beast"],
        5,
        4,
    )
    .with_keywords(&[Keyword::Haste])
}
