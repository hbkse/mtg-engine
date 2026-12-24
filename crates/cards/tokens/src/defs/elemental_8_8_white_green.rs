use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Vigilance;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// An 8/8 green and white Elemental creature token with vigilance.
pub fn token() -> CardDefinition {
    creature(
        "Elemental",
        &[Color::Green, Color::White],
        &["Elemental"],
        8,
        8,
    )
    .with_keywords(&[Vigilance])
}
