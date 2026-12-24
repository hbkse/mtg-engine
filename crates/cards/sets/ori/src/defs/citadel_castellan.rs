use crate::ids::CITADEL_CASTELLAN;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Citadel Castellan: Vigilance (Attacking doesn't cause this creature to tap.)
// Renown 2 (When this creature deals combat damage to a player, if it isn't renowned, put two +1/+1 counters on it and it becomes renowned.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CITADEL_CASTELLAN,
        "Citadel Castellan",
        "{1}{G}{W}",
        &["Human", "Knight"],
        2,
        3,
    )
    .with_keywords(&[Vigilance])
    .with_ability(Ability::renown(2))
}
