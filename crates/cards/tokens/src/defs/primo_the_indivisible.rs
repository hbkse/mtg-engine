use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// Primo, the Indivisible: a legendary 0/0 green and blue Fractal creature
/// token (its size comes from the counters the creating effect puts on it).
pub fn token() -> CardDefinition {
    creature(
        "Primo, the Indivisible",
        &[Color::Green, Color::Blue],
        &["Fractal"],
        0,
        0,
    )
    .legendary()
}
