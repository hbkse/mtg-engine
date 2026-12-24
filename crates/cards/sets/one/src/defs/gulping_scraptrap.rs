use crate::ids::GULPING_SCRAPTRAP;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Gulping Scraptrap: When this creature enters or dies, proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GULPING_SCRAPTRAP,
        "Gulping Scraptrap",
        "{4}{B}",
        &["Phyrexian", "Horror"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_dies()]),
            vec![],
            Effect::Proliferate,
        )
        .with_text("When this creature enters or dies, proliferate."),
    )
}
