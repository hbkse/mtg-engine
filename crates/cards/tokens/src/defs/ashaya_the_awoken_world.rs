use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// Ashaya, the Awoken World, a legendary 4/4 green Elemental creature token.
pub fn token() -> CardDefinition {
    creature(
        "Ashaya, the Awoken World",
        &[Color::Green],
        &["Elemental"],
        4,
        4,
    )
    .legendary()
}
