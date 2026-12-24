use crate::helpers::*;
use crate::ids::MOGG_FLUNKIES;
use mtg_engine_core::card::CardDefinition;

// Mogg Flunkies: This creature can't attack or block alone.
pub fn card() -> CardDefinition {
    let (attack, block) = cant_attack_or_block_alone();
    CardDefinition::creature(MOGG_FLUNKIES, "Mogg Flunkies", "{1}{R}", &["Goblin"], 3, 3)
        .with_ability(attack)
        .with_ability(block)
}
