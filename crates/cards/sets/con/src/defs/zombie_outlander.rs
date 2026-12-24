use crate::ids::ZOMBIE_OUTLANDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Zombie Outlander: Protection from green
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZOMBIE_OUTLANDER,
        "Zombie Outlander",
        "{U}{B}",
        &["Zombie", "Scout"],
        2,
        2,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Green),
    ))
}
