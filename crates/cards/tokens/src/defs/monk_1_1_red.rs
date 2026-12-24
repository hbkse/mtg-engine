use crate::tokens::creature;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature("Monk", &[Color::Red], &["Monk"], 1, 1).with_ability(Ability::prowess())
}
