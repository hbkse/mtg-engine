use crate::tokens::creature;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 green and white Human Soldier creature token with training.
pub fn token() -> CardDefinition {
    creature(
        "Human Soldier",
        &[Color::Green, Color::White],
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_ability(Ability::training())
}
