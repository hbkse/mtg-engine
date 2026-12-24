use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// An X/X blue Shark creature token with flying: the effect that creates it
/// sets its size (rule 111.4; `Effect::CreateSizedTokens`).
pub fn token() -> CardDefinition {
    creature("Shark", &[Color::Blue], &["Shark"], 0, 0)
        .star_pt(true, true)
        .with_keywords(&[Flying])
}
