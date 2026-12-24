use crate::helpers::*;
use crate::ids::MAGMATIC_FORCE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Magmatic Force: At the beginning of each upkeep, this creature deals 3 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAGMATIC_FORCE,
        "Magmatic Force",
        "{5}{R}{R}{R}",
        &["Elemental"],
        7,
        7,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            vec![TargetSpec::any_target()],
            Effect::damage(3, 0),
        )
        .with_text("At the beginning of each upkeep, this creature deals 3 damage to any target."),
    )
}
