use crate::ids::PHERES_BAND_CENTAURS;
use mtg_engine_core::card::CardDefinition;

// Pheres-Band Centaurs:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHERES_BAND_CENTAURS,
        "Pheres-Band Centaurs",
        "{4}{G}",
        &["Centaur", "Warrior"],
        3,
        7,
    )
}
