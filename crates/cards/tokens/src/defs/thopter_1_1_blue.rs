use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::mana::Color;

/// A 1/1 blue Thopter artifact creature token with flying.
pub fn token() -> CardDefinition {
    creature("Thopter", &[Color::Blue], &["Thopter"], 1, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Flying])
}
