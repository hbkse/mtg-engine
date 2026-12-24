use crate::helpers::*;
use crate::ids::GARRULOUS_SYCOPHANT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;

// Garrulous Sycophant: At the beginning of your end step, if you're the monarch, each opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GARRULOUS_SYCOPHANT,
        "Garrulous Sycophant",
        "{2}{B}",
        &["Human", "Advisor"],
        1,
        4,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::you_are_the_monarch(),
            vec![],
            drain_each_opponent(),
        )
        .with_text("At the beginning of your end step, if you're the monarch, each opponent loses 1 life and you gain 1 life."),
    )
}
