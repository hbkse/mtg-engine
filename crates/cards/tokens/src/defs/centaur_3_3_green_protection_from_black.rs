use crate::tokens::creature;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

/// A 3/3 green Centaur creature token with protection from black.
pub fn token() -> CardDefinition {
    creature("Centaur", &[Color::Green], &["Centaur"], 3, 3).with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Black),
    ))
}
