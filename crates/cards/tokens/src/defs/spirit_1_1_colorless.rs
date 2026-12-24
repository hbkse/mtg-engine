use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;

/// A 1/1 colorless Spirit creature token.
pub fn token() -> CardDefinition {
    creature("Spirit", &[], &["Spirit"], 1, 1)
}
