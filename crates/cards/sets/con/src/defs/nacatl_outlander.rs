use crate::ids::NACATL_OUTLANDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Nacatl Outlander: Protection from blue
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NACATL_OUTLANDER,
        "Nacatl Outlander",
        "{R}{G}",
        &["Cat", "Scout"],
        2,
        2,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Blue),
    ))
}
