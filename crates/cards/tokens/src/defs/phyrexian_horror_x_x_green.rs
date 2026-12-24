use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// An X/X green Phyrexian Horror creature token: the effect that creates it
/// sets its size (rule 111.4; `Effect::CreateSizedTokens`).
pub fn token() -> CardDefinition {
    creature(
        "Phyrexian Horror",
        &[Color::Green],
        &["Phyrexian", "Horror"],
        0,
        0,
    )
    .star_pt(true, true)
}
