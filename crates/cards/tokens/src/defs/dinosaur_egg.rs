use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 0/1 green Dinosaur Egg creature token. The token's own Oracle text is
/// empty: Palani's Hatcher gives its Eggs their dies ability.
pub fn token() -> CardDefinition {
    creature("Dinosaur Egg", &[Color::Green], &["Dinosaur", "Egg"], 0, 1)
}
