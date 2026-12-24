use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 4/4 red Dragon Elemental creature token with flying and prowess.
pub fn token() -> CardDefinition {
    creature(
        "Dragon Elemental",
        &[Color::Red],
        &["Dragon", "Elemental"],
        4,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::prowess())
}
