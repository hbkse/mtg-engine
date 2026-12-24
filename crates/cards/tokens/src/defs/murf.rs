use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Indestructible;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// Murf, a legendary 0/1 green Ooze Slug creature token with indestructible.
pub fn token() -> CardDefinition {
    creature("Murf", &[Color::Green], &["Ooze", "Slug"], 0, 1)
        .legendary()
        .with_keywords(&[Indestructible])
}
