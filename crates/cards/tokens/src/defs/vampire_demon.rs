use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 4/3 white and black Vampire Demon creature token with flying.
pub fn token() -> CardDefinition {
    creature(
        "Vampire Demon",
        &[Color::White, Color::Black],
        &["Vampire", "Demon"],
        4,
        3,
    )
    .with_keywords(&[Flying])
}
