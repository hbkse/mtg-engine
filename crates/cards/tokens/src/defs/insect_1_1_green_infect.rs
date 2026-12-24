use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Infect;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 green Phyrexian Insect creature token with infect (rule 111.4;
/// every maker's Oracle text says Phyrexian).
pub fn token() -> CardDefinition {
    creature(
        "Phyrexian Insect",
        &[Color::Green],
        &["Phyrexian", "Insect"],
        1,
        1,
    )
    .with_keywords(&[Infect])
}
