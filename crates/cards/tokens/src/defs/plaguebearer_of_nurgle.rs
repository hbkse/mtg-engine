use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/3 black Demon creature token named Plaguebearer of Nurgle.
pub fn token() -> CardDefinition {
    creature("Plaguebearer of Nurgle", &[Color::Black], &["Demon"], 1, 3)
}
