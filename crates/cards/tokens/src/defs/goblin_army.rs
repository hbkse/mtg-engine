use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// The token amass Goblins creates (rule 701.47a).
pub fn token() -> CardDefinition {
    creature("Goblin Army", &[Color::Black], &["Goblin", "Army"], 0, 0)
}
