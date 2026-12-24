use crate::tokens::creature;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 3/3 black, red, and green Cat Dragon creature token with flying.
pub fn token() -> CardDefinition {
    creature(
        "Cat Dragon",
        &[Color::Black, Color::Red, Color::Green],
        &["Cat", "Dragon"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
}
