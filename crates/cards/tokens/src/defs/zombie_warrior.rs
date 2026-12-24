use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Vigilance;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 4/4 black Zombie Warrior creature token with vigilance.
pub fn token() -> CardDefinition {
    creature(
        "Zombie Warrior",
        &[Color::Black],
        &["Zombie", "Warrior"],
        4,
        4,
    )
    .with_keywords(&[Vigilance])
}
