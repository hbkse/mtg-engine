use crate::helpers::*;
use crate::ids::PANICKED_ALTISAUR;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;

// Panicked Altisaur: Reach
// {T}: This creature deals 2 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PANICKED_ALTISAUR,
        "Panicked Altisaur",
        "{4}{R}",
        &["Dinosaur"],
        4,
        5,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::activated(vec![Cost::Tap], vec![], damage_each_opponent(2))
            .with_text("{T}: This creature deals 2 damage to each opponent."),
    )
}
