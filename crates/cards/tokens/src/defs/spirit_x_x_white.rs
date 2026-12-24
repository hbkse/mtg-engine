use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// An X/X white Spirit creature token: the effect that creates it sets its
/// size (rule 111.4; endure, 701.63a; `Effect::CreateSizedTokens`).
pub fn token() -> CardDefinition {
    creature("Spirit", &[Color::White], &["Spirit"], 0, 0).star_pt(true, true)
}
