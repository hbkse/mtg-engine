use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;

pub fn token() -> CardDefinition {
    creature("Sliver", &[], &["Sliver"], 1, 1)
}
