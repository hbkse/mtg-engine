use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Lifelink;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 black Vampire Rogue creature token with lifelink.
pub fn token() -> CardDefinition {
    creature(
        "Vampire Rogue",
        &[Color::Black],
        &["Vampire", "Rogue"],
        1,
        1,
    )
    .with_keywords(&[Lifelink])
}
