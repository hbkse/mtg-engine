use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::{Flying, Indestructible};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// Marit Lage, a legendary 20/20 black Avatar creature token with flying and
/// indestructible.
pub fn token() -> CardDefinition {
    creature("Marit Lage", &[Color::Black], &["Avatar"], 20, 20)
        .legendary()
        .with_keywords(&[Flying, Indestructible])
}
