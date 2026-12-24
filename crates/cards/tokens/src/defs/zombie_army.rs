use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// The token amass Zombies creates (rule 701.47a).
pub fn token() -> CardDefinition {
    creature("Zombie Army", &[Color::Black], &["Zombie", "Army"], 0, 0)
}
