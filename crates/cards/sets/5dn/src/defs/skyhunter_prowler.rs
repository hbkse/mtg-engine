use crate::ids::SKYHUNTER_PROWLER;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Skyhunter Prowler: Flying, vigilance (This creature can't be blocked except by creatures with flying or reach, and attacking doesn't cause this creature to tap.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYHUNTER_PROWLER,
        "Skyhunter Prowler",
        "{2}{W}",
        &["Cat", "Knight"],
        1,
        3,
    )
    .with_keywords(&[Flying, Vigilance])
}
