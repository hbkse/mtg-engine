use crate::tokens::creature;
use mtg_engine_core::card::{CardDefinition, CardType};

/// A 3/3 colourless Golem enchantment artifact creature token.
pub fn token() -> CardDefinition {
    creature("Golem", &[], &["Golem"], 3, 3)
        .also_type(CardType::Enchantment)
        .also_type(CardType::Artifact)
}
