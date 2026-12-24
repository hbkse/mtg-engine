use crate::ids::FIREFIEND_ELEMENTAL;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Firefiend Elemental: Haste (This creature can attack and {T} as soon as it comes under your control.)
// Renown 1 (When this creature deals combat damage to a player, if it isn't renowned, put a +1/+1 counter on it and it becomes renowned.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIREFIEND_ELEMENTAL,
        "Firefiend Elemental",
        "{3}{R}",
        &["Elemental"],
        3,
        2,
    )
    .with_keywords(&[Haste])
    .with_ability(Ability::renown(1))
}
