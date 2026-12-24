use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// An X/X black and green Spirit Warrior creature token: the effect that
/// creates it sets its size (rule 111.4; `Effect::CreateSizedTokens`).
pub fn token() -> CardDefinition {
    creature(
        "Spirit Warrior",
        &[Color::Black, Color::Green],
        &["Spirit", "Warrior"],
        0,
        0,
    )
    .star_pt(true, true)
}
