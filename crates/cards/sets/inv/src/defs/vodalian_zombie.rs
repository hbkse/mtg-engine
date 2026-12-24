use crate::ids::VODALIAN_ZOMBIE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Vodalian Zombie: Protection from green
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VODALIAN_ZOMBIE,
        "Vodalian Zombie",
        "{U}{B}",
        &["Merfolk", "Zombie"],
        2,
        2,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Green),
    ))
}
