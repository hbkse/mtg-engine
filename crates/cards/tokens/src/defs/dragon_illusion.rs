use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::{Flying, Haste};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// An X/X red Dragon Illusion creature token with flying and haste: the
/// effect that creates it sets its size (rule 111.4).
pub fn token() -> CardDefinition {
    creature(
        "Dragon Illusion",
        &[Color::Red],
        &["Dragon", "Illusion"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_keywords(&[Flying, Haste])
}
