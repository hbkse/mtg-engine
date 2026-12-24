use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Islandwalk;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature(
        "Alien Salamander",
        &[Color::Green],
        &["Alien", "Salamander"],
        2,
        2,
    )
    .with_keywords(&[Islandwalk])
}
