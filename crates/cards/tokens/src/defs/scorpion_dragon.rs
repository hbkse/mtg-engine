use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::{Flying, Haste};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 4/4 red Scorpion Dragon creature token with flying and haste.
pub fn token() -> CardDefinition {
    creature(
        "Scorpion Dragon",
        &[Color::Red],
        &["Scorpion", "Dragon"],
        4,
        4,
    )
    .with_keywords(&[Flying, Haste])
}
