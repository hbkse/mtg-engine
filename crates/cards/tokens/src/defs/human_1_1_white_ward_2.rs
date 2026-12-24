use crate::tokens::creature;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature("Human", &[Color::White], &["Human"], 1, 1).with_ability(Ability::ward("{2}", 0))
}
