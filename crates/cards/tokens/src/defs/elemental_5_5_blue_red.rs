use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 5/5 blue and red Elemental creature token with flying.
pub fn token() -> CardDefinition {
    creature(
        "Elemental",
        &[Color::Blue, Color::Red],
        &["Elemental"],
        5,
        5,
    )
    .with_keywords(&[Flying])
}
