use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::mana::Color;

/// A 3/1 red Elemental enchantment creature token.
pub fn token() -> CardDefinition {
    creature("Elemental", &[Color::Red], &["Elemental"], 3, 1).also_type(CardType::Enchantment)
}
