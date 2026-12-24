use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Islandwalk;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 blue Squid creature token with islandwalk (rule 702.14c).
pub fn token() -> CardDefinition {
    creature("Squid", &[Color::Blue], &["Squid"], 1, 1).with_keywords(&[Islandwalk])
}
