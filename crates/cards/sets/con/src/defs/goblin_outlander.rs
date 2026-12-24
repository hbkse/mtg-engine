use crate::ids::GOBLIN_OUTLANDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Goblin Outlander: Protection from white
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_OUTLANDER,
        "Goblin Outlander",
        "{B}{R}",
        &["Goblin", "Scout"],
        2,
        2,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::White),
    ))
}
