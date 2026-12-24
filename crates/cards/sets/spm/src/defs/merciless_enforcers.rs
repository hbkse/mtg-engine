use crate::helpers::*;
use crate::ids::MERCILESS_ENFORCERS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Merciless Enforcers: Lifelink
// {3}{B}: This creature deals 1 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERCILESS_ENFORCERS,
        "Merciless Enforcers",
        "{1}{B}",
        &["Human", "Mercenary", "Villain"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        Ability::activated(vec![mana("{3}{B}")], vec![], damage_each_opponent(1))
            .with_text("{3}{B}: This creature deals 1 damage to each opponent."),
    )
}
