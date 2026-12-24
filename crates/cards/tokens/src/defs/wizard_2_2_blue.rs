use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/2 blue Wizard creature token.
pub fn token() -> CardDefinition {
    creature("Wizard", &[Color::Blue], &["Wizard"], 2, 2)
}
