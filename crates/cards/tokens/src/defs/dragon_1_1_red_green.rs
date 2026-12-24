use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 red and green Dragon creature token with flying and devour 2.
pub fn token() -> CardDefinition {
    creature("Dragon", &[Color::Red, Color::Green], &["Dragon"], 1, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::devour(2))
}
