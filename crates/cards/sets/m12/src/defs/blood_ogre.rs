use crate::ids::BLOOD_OGRE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Blood Ogre: Bloodthirst 1 (If an opponent was dealt damage this turn, this creature enters with a +1/+1 counter on it.)
// First strike (This creature deals combat damage before creatures without first strike.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOOD_OGRE,
        "Blood Ogre",
        "{2}{R}",
        &["Ogre", "Warrior"],
        2,
        2,
    )
    .with_keywords(&[FirstStrike])
    .with_ability(Ability::bloodthirst(1))
}
