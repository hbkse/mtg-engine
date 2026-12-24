use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::mana::Color;

/// A 2/2 black Necron Warrior artifact creature token.
pub fn token() -> CardDefinition {
    creature(
        "Necron Warrior",
        &[Color::Black],
        &["Necron", "Warrior"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
}
