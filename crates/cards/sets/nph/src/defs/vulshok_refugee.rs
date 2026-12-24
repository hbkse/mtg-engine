use crate::ids::VULSHOK_REFUGEE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Vulshok Refugee: Protection from red
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VULSHOK_REFUGEE,
        "Vulshok Refugee",
        "{1}{R}{R}",
        &["Human", "Warrior"],
        3,
        2,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Red),
    ))
}
