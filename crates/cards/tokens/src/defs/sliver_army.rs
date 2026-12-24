use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 0/0 black Sliver Army creature token, made by "amass Slivers N" (rule
/// 701.47a).
pub fn token() -> CardDefinition {
    creature("Sliver Army", &[Color::Black], &["Sliver", "Army"], 0, 0)
}
