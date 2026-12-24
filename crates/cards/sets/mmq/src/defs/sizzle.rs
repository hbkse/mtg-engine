use crate::helpers::*;
use crate::ids::SIZZLE;
use mtg_engine_core::card::CardDefinition;

// Sizzle: Sizzle deals 3 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SIZZLE, "Sizzle", "{2}{R}").spell(vec![], damage_each_opponent(3))
}
