use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/2 red Gremlin creature token.
pub fn token() -> CardDefinition {
    creature("Gremlin", &[Color::Red], &["Gremlin"], 2, 2)
}
