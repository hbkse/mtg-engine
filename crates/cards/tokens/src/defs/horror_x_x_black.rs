use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// An X/X black Horror creature token: the effect that creates it sets its
/// size (rule 111.4; `Effect::sized_tokens`).
pub fn token() -> CardDefinition {
    creature("Horror", &[Color::Black], &["Horror"], 0, 0).star_pt(true, true)
}
