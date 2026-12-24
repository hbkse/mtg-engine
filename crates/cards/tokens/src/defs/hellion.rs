use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 4/4 red Hellion creature token (Scryfall's has no abilities).
pub fn token() -> CardDefinition {
    creature("Hellion", &[Color::Red], &["Hellion"], 4, 4)
}
