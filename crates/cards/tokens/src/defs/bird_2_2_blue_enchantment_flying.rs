use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::mana::Color;

/// A 2/2 blue Bird enchantment creature token with flying.
pub fn token() -> CardDefinition {
    creature("Bird", &[Color::Blue], &["Bird"], 2, 2)
        .also_type(CardType::Enchantment)
        .with_keywords(&[Flying])
}
