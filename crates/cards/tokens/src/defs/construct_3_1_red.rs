use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::mana::Color;

/// A 3/1 red Construct artifact creature token with haste.
pub fn token() -> CardDefinition {
    creature("Construct", &[Color::Red], &["Construct"], 3, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Haste])
}
