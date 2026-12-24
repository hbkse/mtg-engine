use crate::ids::TORSTEN_VON_URSUS;
use mtg_engine_core::card::CardDefinition;

// Torsten Von Ursus
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TORSTEN_VON_URSUS,
        "Torsten Von Ursus",
        "{3}{G}{G}{W}",
        &["Human", "Soldier"],
        5,
        5,
    )
    .legendary()
}
