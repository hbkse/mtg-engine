use crate::helpers::*;
use crate::ids::EMBER_BEAST;
use mtg_engine_core::card::CardDefinition;

// Ember Beast: This creature can't attack or block alone.
pub fn card() -> CardDefinition {
    let (attack, block) = cant_attack_or_block_alone();
    CardDefinition::creature(EMBER_BEAST, "Ember Beast", "{2}{R}", &["Beast"], 3, 4)
        .with_ability(attack)
        .with_ability(block)
}
