use crate::ids::SILVERBEAK_GRIFFIN;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Silverbeak Griffin: Flying (This creature can't be blocked except by creatures with flying or reach.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILVERBEAK_GRIFFIN,
        "Silverbeak Griffin",
        "{W}{W}",
        &["Griffin"],
        2,
        2,
    )
    .with_keywords(&[Flying])
}
