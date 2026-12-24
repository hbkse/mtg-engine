use crate::ids::SHIVAN_ZOMBIE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Shivan Zombie: Protection from white
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHIVAN_ZOMBIE,
        "Shivan Zombie",
        "{B}{R}",
        &["Phyrexian", "Barbarian", "Zombie"],
        2,
        2,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::White),
    ))
}
