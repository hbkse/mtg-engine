use crate::tokens::creature;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 2/2 green Cat Warrior creature token with forestwalk.
pub fn token() -> CardDefinition {
    creature("Cat Warrior", &[Color::Green], &["Cat", "Warrior"], 2, 2)
        .with_keywords(&[Keyword::Forestwalk])
}
