use crate::ids::RHOX_MAULERS;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Rhox Maulers: Trample (This creature can deal excess combat damage to the player or planeswalker it's attacking.)
// Renown 2 (When this creature deals combat damage to a player, if it isn't renowned, put two +1/+1 counters on it and it becomes renowned.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RHOX_MAULERS,
        "Rhox Maulers",
        "{4}{G}",
        &["Rhino", "Soldier"],
        4,
        4,
    )
    .with_keywords(&[Trample])
    .with_ability(Ability::renown(2))
}
