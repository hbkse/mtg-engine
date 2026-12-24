use crate::helpers::*;
use crate::ids::CELESTIAL_FORCE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::turn::Step;

// Celestial Force: At the beginning of each upkeep, you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CELESTIAL_FORCE,
        "Celestial Force",
        "{5}{W}{W}{W}",
        &["Elemental"],
        7,
        7,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            vec![],
            Effect::gain_life(3),
        )
        .with_text("At the beginning of each upkeep, you gain 3 life."),
    )
}
