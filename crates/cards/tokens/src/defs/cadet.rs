use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;

/// "A 2/2 colorless Wizard Soldier creature token named Cadet".
pub fn token() -> CardDefinition {
    creature("Cadet", &[], &["Wizard", "Soldier"], 2, 2)
}
