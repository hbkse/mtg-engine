use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Reach;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::Color;

/// A 1/3 green Spider enchantment creature token with reach.
pub fn token() -> CardDefinition {
    creature("Spider", &[Color::Green], &["Spider"], 1, 3)
        .also_type(CardType::Enchantment)
        .with_keywords(&[Reach])
}
