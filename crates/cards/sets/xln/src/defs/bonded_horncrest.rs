use crate::helpers::*;
use crate::ids::BONDED_HORNCREST;
use mtg_engine_core::card::*;

// Bonded Horncrest: This creature can't attack or block alone.
pub fn card() -> CardDefinition {
    let (attack, block) = cant_attack_or_block_alone();
    CardDefinition::creature(
        BONDED_HORNCREST,
        "Bonded Horncrest",
        "{3}{R}",
        &["Dinosaur"],
        5,
        5,
    )
    .with_ability(attack)
    .with_ability(block)
}
