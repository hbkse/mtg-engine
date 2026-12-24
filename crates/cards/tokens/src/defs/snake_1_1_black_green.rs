use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Deathtouch;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::Color;

/// A 1/1 black and green Snake enchantment creature token with deathtouch.
pub fn token() -> CardDefinition {
    creature("Snake", &[Color::Black, Color::Green], &["Snake"], 1, 1)
        .also_type(CardType::Enchantment)
        .with_keywords(&[Deathtouch])
}
