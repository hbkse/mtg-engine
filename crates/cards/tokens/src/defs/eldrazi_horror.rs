use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;

pub fn token() -> CardDefinition {
    creature("Eldrazi Horror", &[], &["Eldrazi", "Horror"], 3, 2)
}
