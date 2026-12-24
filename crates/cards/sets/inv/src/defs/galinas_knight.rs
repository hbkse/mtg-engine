use crate::ids::GALINAS_KNIGHT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Galina's Knight: Protection from red
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GALINAS_KNIGHT,
        "Galina's Knight",
        "{W}{U}",
        &["Merfolk", "Knight"],
        2,
        2,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Red),
    ))
}
