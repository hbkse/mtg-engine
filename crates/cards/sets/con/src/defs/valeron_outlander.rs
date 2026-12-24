use crate::ids::VALERON_OUTLANDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Valeron Outlander: Protection from black
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VALERON_OUTLANDER,
        "Valeron Outlander",
        "{G}{W}",
        &["Human", "Scout"],
        2,
        2,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Black),
    ))
}
