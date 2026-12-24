use crate::helpers::*;
use crate::ids::MARTIAL_LAW;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Martial Law: At the beginning of your upkeep, detain target creature an opponent controls. (Until your next turn, that creature can't attack or block and its activated abilities can't be activated.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MARTIAL_LAW, "Martial Law", "{2}{W}{W}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::You),
            vec![TargetSpec::object(opponents_creature())],
            Effect::detain(Objects::Target(0)),
        )
        .with_text("At the beginning of your upkeep, detain target creature an opponent controls."),
    )
}
