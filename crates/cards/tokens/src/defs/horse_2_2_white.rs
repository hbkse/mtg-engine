use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, Keyword::Horsemanship};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

/// "Doctors you control have horsemanship."
pub fn token() -> CardDefinition {
    creature("Horse", &[Color::White], &["Horse"], 2, 2).with_ability(Ability::grant(
        ObjectFilter::permanent().subtype("Doctor").you_control(),
        Horsemanship,
    ))
}
