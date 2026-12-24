use crate::ids::AKROAN_SERGEANT;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Akroan Sergeant: First strike (This creature deals combat damage before creatures without first strike.)
// Renown 1 (When this creature deals combat damage to a player, if it isn't renowned, put a +1/+1 counter on it and it becomes renowned.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AKROAN_SERGEANT,
        "Akroan Sergeant",
        "{2}{R}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[FirstStrike])
    .with_ability(Ability::renown(1))
}
