use crate::ids::SEEKER_OF_SLAANESH;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;

// Seeker of Slaanesh: Haste
// Allure of Slaanesh — Each opponent must attack with at least one creature each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEEKER_OF_SLAANESH,
        "Seeker of Slaanesh",
        "{3}{R}",
        &["Demon"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::Static(
        StaticAbility::must_attack_with_at_least_one_creature(Who::Opponent),
    ))
}
