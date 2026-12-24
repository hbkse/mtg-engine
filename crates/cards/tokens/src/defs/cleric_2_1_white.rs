use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::mana::Color;

/// A 2/1 white Cleric enchantment creature token.
pub fn token() -> CardDefinition {
    creature("Cleric", &[Color::White], &["Cleric"], 2, 1).also_type(CardType::Enchantment)
}
