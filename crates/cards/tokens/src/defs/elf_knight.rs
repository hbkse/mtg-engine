use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Vigilance;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/2 green and white Elf Knight creature token with vigilance.
pub fn token() -> CardDefinition {
    creature(
        "Elf Knight",
        &[Color::Green, Color::White],
        &["Elf", "Knight"],
        2,
        2,
    )
    .with_keywords(&[Vigilance])
}
