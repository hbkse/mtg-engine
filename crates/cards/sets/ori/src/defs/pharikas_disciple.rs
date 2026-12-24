use crate::ids::PHARIKAS_DISCIPLE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Pharika's Disciple: Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
// Renown 1 (When this creature deals combat damage to a player, if it isn't renowned, put a +1/+1 counter on it and it becomes renowned.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHARIKAS_DISCIPLE,
        "Pharika's Disciple",
        "{3}{G}",
        &["Centaur", "Warrior"],
        2,
        3,
    )
    .with_keywords(&[Deathtouch])
    .with_ability(Ability::renown(1))
}
