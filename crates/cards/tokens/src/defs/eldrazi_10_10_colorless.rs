use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;

/// A 10/10 colorless Eldrazi creature token.
pub fn token() -> CardDefinition {
    creature("Eldrazi", &[], &["Eldrazi"], 10, 10)
}
