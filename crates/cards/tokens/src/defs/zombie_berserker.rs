use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature(
        "Zombie Berserker",
        &[Color::Black],
        &["Zombie", "Berserker"],
        2,
        2,
    )
}
