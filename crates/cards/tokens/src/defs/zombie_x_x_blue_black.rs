use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Menace;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// An X/X blue and black Zombie creature token with menace: the effect that
/// creates it sets its size (rule 111.4; `Effect::CreateSizedTokens`).
pub fn token() -> CardDefinition {
    creature("Zombie", &[Color::Blue, Color::Black], &["Zombie"], 0, 0)
        .star_pt(true, true)
        .with_keywords(&[Menace])
}
