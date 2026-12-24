use crate::ids::MAHAMOTI_DJINN;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Mahamoti Djinn: Flying (This creature can't be blocked except by creatures with flying or reach.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAHAMOTI_DJINN,
        "Mahamoti Djinn",
        "{4}{U}{U}",
        &["Djinn"],
        5,
        6,
    )
    .with_keywords(&[Flying])
}
