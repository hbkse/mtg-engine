use crate::ids::OVERSOUL_OF_DUSK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Oversoul of Dusk: Protection from blue, from black, and from red
pub fn card() -> CardDefinition {
    let from = |c: Color| Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).color(c));
    CardDefinition::creature(
        OVERSOUL_OF_DUSK,
        "Oversoul of Dusk",
        "{G/W}{G/W}{G/W}{G/W}{G/W}",
        &["Spirit", "Avatar"],
        5,
        5,
    )
    // Rule 702.16.
    .with_ability(from(Color::Blue))
    .with_ability(from(Color::Black))
    .with_ability(from(Color::Red))
}
