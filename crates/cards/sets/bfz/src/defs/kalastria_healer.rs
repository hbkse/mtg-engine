use crate::helpers::*;
use crate::ids::KALASTRIA_HEALER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;

// Kalastria Healer: Rally — Whenever this creature or another Ally you control enters, each opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KALASTRIA_HEALER,
        "Kalastria Healer",
        "{1}{B}",
        &["Vampire", "Cleric", "Ally"],
        1,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), another_ally_enters()]),
            vec![],
            drain(1),
        )
        .with_text("Rally — Whenever this creature or another Ally you control enters, each opponent loses 1 life and you gain 1 life."),
    )
}
