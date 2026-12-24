use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::mana::Color;

/// A 1/1 white Soldier enchantment creature token.
pub fn token() -> CardDefinition {
    creature("Soldier", &[Color::White], &["Soldier"], 1, 1).also_type(CardType::Enchantment)
}
