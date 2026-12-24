use crate::ids::REPENTANT_BLACKSMITH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Repentant Blacksmith: Protection from red
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REPENTANT_BLACKSMITH,
        "Repentant Blacksmith",
        "{1}{W}",
        &["Human"],
        1,
        2,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Red),
    ))
}
