use crate::tokens::creature;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::Color;

pub fn token() -> CardDefinition {
    creature("Robot Warrior", &[Color::Blue], &["Robot", "Warrior"], 3, 3)
        .also_type(CardType::Artifact)
}
