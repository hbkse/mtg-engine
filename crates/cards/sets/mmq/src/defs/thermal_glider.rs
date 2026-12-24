use crate::ids::THERMAL_GLIDER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Thermal Glider: Flying, protection from red
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THERMAL_GLIDER,
        "Thermal Glider",
        "{2}{W}",
        &["Human", "Rebel"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Red),
    ))
}
