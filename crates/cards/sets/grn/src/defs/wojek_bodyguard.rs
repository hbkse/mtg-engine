use crate::helpers::*;
use crate::ids::WOJEK_BODYGUARD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Wojek Bodyguard: Mentor (Whenever this creature attacks, put a +1/+1 counter on target attacking creature with lesser power.)
// This creature can't attack or block alone.
pub fn card() -> CardDefinition {
    let (attack_alone, block_alone) = cant_attack_or_block_alone();
    CardDefinition::creature(
        WOJEK_BODYGUARD,
        "Wojek Bodyguard",
        "{2}{R}",
        &["Human", "Soldier"],
        3,
        3,
    )
    .with_ability(Ability::mentor())
    .with_ability(attack_alone)
    .with_ability(block_alone)
}
