use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Decayed;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/2 black Zombie creature token with decayed.
pub fn token() -> CardDefinition {
    creature("Zombie", &[Color::Black], &["Zombie"], 2, 2).with_keywords(&[Decayed])
}
