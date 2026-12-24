use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Indestructible;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// The Book of Vile Darkness's Vecna, before its triggered abilities.
pub fn token() -> CardDefinition {
    creature("Vecna", &[Color::Black], &["Zombie", "God"], 8, 8)
        .legendary()
        .with_keywords(&[Indestructible])
}
