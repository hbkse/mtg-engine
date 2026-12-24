use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// An X/X black Vampire creature token: the effect that creates it sets its
/// size (rule 111.4; `Effect::CreateSizedTokens`).
pub fn token() -> CardDefinition {
    creature("Vampire", &[Color::Black], &["Vampire"], 0, 0).star_pt(true, true)
}
