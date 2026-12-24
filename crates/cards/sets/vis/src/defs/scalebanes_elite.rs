use crate::ids::SCALEBANES_ELITE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Scalebane's Elite: Protection from black
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCALEBANES_ELITE,
        "Scalebane's Elite",
        "{3}{G}{W}",
        &["Human", "Soldier"],
        4,
        4,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Black),
    ))
}
