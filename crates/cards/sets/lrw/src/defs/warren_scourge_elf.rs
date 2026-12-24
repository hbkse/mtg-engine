use crate::ids::WARREN_SCOURGE_ELF;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Warren-Scourge Elf: Protection from Goblins
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WARREN_SCOURGE_ELF,
        "Warren-Scourge Elf",
        "{1}{G}",
        &["Elf", "Warrior"],
        1,
        1,
    )
    // Rule 702.16.
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).subtype("Goblin"),
    ))
}
