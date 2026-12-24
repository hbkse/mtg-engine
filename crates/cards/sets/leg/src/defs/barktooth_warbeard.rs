use crate::ids::BARKTOOTH_WARBEARD;
use mtg_engine_core::card::CardDefinition;

// Barktooth Warbeard
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BARKTOOTH_WARBEARD,
        "Barktooth Warbeard",
        "{4}{B}{R}{R}",
        &["Human", "Warrior"],
        6,
        5,
    )
    .legendary()
}
