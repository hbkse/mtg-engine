use crate::ids::WAR_ORACLE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// War Oracle: Lifelink (Damage dealt by this creature also causes you to gain that much life.)
// Renown 1 (When this creature deals combat damage to a player, if it isn't renowned, put a +1/+1 counter on it and it becomes renowned.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WAR_ORACLE,
        "War Oracle",
        "{2}{W}{W}",
        &["Human", "Cleric"],
        3,
        3,
    )
    .with_keywords(&[Lifelink])
    .with_ability(Ability::renown(1))
}
