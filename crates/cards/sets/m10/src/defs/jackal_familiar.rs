use crate::helpers::*;
use crate::ids::JACKAL_FAMILIAR;
use mtg_engine_core::card::CardDefinition;

// Jackal Familiar: This creature can't attack or block alone.
pub fn card() -> CardDefinition {
    let (attack, block) = cant_attack_or_block_alone();
    CardDefinition::creature(JACKAL_FAMILIAR, "Jackal Familiar", "{R}", &["Jackal"], 2, 2)
        .with_ability(attack)
        .with_ability(block)
}
