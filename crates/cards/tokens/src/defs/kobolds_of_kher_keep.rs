use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 0/1 red Kobold creature token named Kobolds of Kher Keep.
pub fn token() -> CardDefinition {
    creature("Kobolds of Kher Keep", &[Color::Red], &["Kobold"], 0, 1)
}
