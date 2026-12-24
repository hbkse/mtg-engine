use crate::tokens::creature;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

/// A 2/2 white Knight creature token with protection from red.
pub fn token() -> CardDefinition {
    creature("Knight", &[Color::White], &["Knight"], 2, 2).with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Red),
    ))
}
