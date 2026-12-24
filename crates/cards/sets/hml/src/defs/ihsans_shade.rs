use crate::ids::IHSANS_SHADE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Ihsan's Shade: Protection from white
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IHSANS_SHADE,
        "Ihsan's Shade",
        "{3}{B}{B}{B}",
        &["Shade", "Knight"],
        5,
        5,
    )
    .legendary()
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::White),
    ))
}
