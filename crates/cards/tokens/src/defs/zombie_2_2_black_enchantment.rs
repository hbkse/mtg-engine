use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::mana::Color;

/// A 2/2 black Zombie enchantment creature token.
pub fn token() -> CardDefinition {
    creature("Zombie", &[Color::Black], &["Zombie"], 2, 2).also_type(CardType::Enchantment)
}
