use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;

/// A 2/2 colorless Spirit creature token.
pub fn token() -> CardDefinition {
    creature("Spirit", &[], &["Spirit"], 2, 2)
}
