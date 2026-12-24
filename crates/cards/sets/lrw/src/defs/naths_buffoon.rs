use crate::ids::NATHS_BUFFOON;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Nath's Buffoon: Protection from Elves
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NATHS_BUFFOON,
        "Nath's Buffoon",
        "{1}{B}",
        &["Goblin", "Rogue"],
        1,
        1,
    )
    // Rule 702.16.
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).subtype("Elf"),
    ))
}
