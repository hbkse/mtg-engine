use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::{Defender, Reach};
use mtg_engine_core::card::CardDefinition;

/// "A 0/3 colorless Wall creature token with defender and reach".
pub fn token() -> CardDefinition {
    creature("Wall", &[], &["Wall"], 0, 3).with_keywords(&[Defender, Reach])
}
