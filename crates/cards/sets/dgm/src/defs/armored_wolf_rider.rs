use crate::ids::ARMORED_WOLF_RIDER;
use mtg_engine_core::card::CardDefinition;

// Armored Wolf-Rider:
// Armored Wolf-Rider
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARMORED_WOLF_RIDER,
        "Armored Wolf-Rider",
        "{3}{G}{W}",
        &["Elf", "Knight"],
        4,
        6,
    )
}
