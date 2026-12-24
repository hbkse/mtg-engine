use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// An X/X green Dinosaur Beast creature token with trample: the effect that
/// creates it sets its size (rule 111.4; `Effect::CreateSizedTokens`).
pub fn token() -> CardDefinition {
    creature(
        "Dinosaur Beast",
        &[Color::Green],
        &["Dinosaur", "Beast"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_keywords(&[Trample])
}
