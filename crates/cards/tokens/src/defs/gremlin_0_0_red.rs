use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::mana::Color;

/// A 0/0 red Gremlin artifact creature.
pub fn token() -> CardDefinition {
    creature("Gremlin", &[Color::Red], &["Gremlin"], 0, 0).also_type(CardType::Artifact)
}
