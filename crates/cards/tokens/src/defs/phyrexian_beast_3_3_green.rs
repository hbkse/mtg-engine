use crate::tokens::creature;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 3/3 green Phyrexian Beast creature token with toxic 1.
pub fn token() -> CardDefinition {
    creature(
        "Phyrexian Beast",
        &[Color::Green],
        &["Phyrexian", "Beast"],
        3,
        3,
    )
    .with_ability(Ability::toxic(1))
}
