use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// The token amass Orcs creates (rule 701.47a).
pub fn token() -> CardDefinition {
    creature("Orc Army", &[Color::Black], &["Orc", "Army"], 0, 0)
}
