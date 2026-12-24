use crate::ids::GRIZZLED_OUTRIDER;
use mtg_engine_core::card::CardDefinition;

// Grizzled Outrider:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRIZZLED_OUTRIDER,
        "Grizzled Outrider",
        "{4}{G}",
        &["Elf", "Warrior"],
        5,
        5,
    )
}
