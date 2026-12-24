use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature("Glimmer", &[Color::White], &["Glimmer"], 1, 1).also_type(CardType::Enchantment)
}
