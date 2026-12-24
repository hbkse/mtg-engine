use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// Voja Fenstalker: a legendary 5/5 green and white Wolf creature token
/// with trample.
pub fn token() -> CardDefinition {
    creature(
        "Voja Fenstalker",
        &[Color::Green, Color::White],
        &["Wolf"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Trample])
}
