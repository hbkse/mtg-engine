use crate::helpers::*;
use crate::ids::VICTORYS_ENVOY;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::turn::Step;

// Victory's Envoy: At the beginning of your upkeep, put a +1/+1 counter on each other creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VICTORYS_ENVOY,
        "Victory's Envoy",
        "{3}{W}{W}",
        &["Human", "Cleric"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::You),
            vec![],
            plus_one_counter(Objects::Matching(creatures_you_control().other())),
        )
        .with_text("At the beginning of your upkeep, put a +1/+1 counter on each other creature you control."),
    )
}
