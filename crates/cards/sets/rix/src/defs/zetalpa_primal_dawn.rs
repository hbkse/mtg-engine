use crate::ids::ZETALPA_PRIMAL_DAWN;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Zetalpa, Primal Dawn: Flying, double strike, vigilance, trample, indestructible.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZETALPA_PRIMAL_DAWN,
        "Zetalpa, Primal Dawn",
        "{6}{W}{W}",
        &["Elder", "Dinosaur"],
        4,
        8,
    )
    .legendary()
    .with_keywords(&[Flying, DoubleStrike, Vigilance, Trample, Indestructible])
}
