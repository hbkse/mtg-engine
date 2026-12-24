use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 red Warrior creature token (mobilize's, rule 702.181a).
pub fn token() -> CardDefinition {
    creature("Warrior", &[Color::Red], &["Warrior"], 1, 1)
}
