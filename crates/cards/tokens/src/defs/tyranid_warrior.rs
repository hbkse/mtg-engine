use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 3/3 green Tyranid Warrior creature token with trample.
pub fn token() -> CardDefinition {
    creature(
        "Tyranid Warrior",
        &[Color::Green],
        &["Tyranid", "Warrior"],
        3,
        3,
    )
    .with_keywords(&[Trample])
}
