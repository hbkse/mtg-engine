use crate::tokens::creature;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 1/1 blue and red Otter creature token with prowess.
pub fn token() -> CardDefinition {
    creature("Otter", &[Color::Blue, Color::Red], &["Otter"], 1, 1).with_ability(Ability::prowess())
}
