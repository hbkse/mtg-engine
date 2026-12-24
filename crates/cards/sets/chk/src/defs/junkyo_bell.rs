use crate::helpers::*;
use crate::ids::JUNKYO_BELL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Junkyo Bell: At the beginning of your upkeep, you may have target creature you control get +X/+X until end of turn, where X is the number of creatures you control. If you do, sacrifice that creature at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(JUNKYO_BELL, "Junkyo Bell", "{4}")
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![TargetSpec::object(creatures_you_control())], Effect::Optional { effect: Box::new(Effect::seq(vec![
    Effect::Pump { what: Objects::Target(0), power: count(creatures_you_control()), toughness: count(creatures_you_control()) },
    at_next_end_step(Effect::sacrifice(Objects::Target(0))),
])) }).with_text("At the beginning of your upkeep, you may have target creature you control get +X/+X until end of turn, where X is the number of creatures you control. If you do, sacrifice that creature at the beginning of the next end step."))
}
