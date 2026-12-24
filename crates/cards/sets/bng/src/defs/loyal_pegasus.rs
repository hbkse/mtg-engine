use crate::helpers::*;
use crate::ids::LOYAL_PEGASUS;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Loyal Pegasus: Flying
// This creature can't attack or block alone.
pub fn card() -> CardDefinition {
    let (attack, block) = cant_attack_or_block_alone();
    CardDefinition::creature(LOYAL_PEGASUS, "Loyal Pegasus", "{W}", &["Pegasus"], 2, 1)
        .with_keywords(&[Flying])
        .with_ability(attack)
        .with_ability(block)
}
