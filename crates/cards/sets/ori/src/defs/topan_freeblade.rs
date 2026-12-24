use crate::ids::TOPAN_FREEBLADE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Topan Freeblade: Vigilance (Attacking doesn't cause this creature to tap.)
// Renown 1 (When this creature deals combat damage to a player, if it isn't renowned, put a +1/+1 counter on it and it becomes renowned.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOPAN_FREEBLADE,
        "Topan Freeblade",
        "{1}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Vigilance])
    .with_ability(Ability::renown(1))
}
