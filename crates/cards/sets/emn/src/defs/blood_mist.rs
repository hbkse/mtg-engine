use crate::helpers::*;
use crate::ids::BLOOD_MIST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Blood Mist: At the beginning of combat on your turn, target creature you control gains double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BLOOD_MIST, "Blood Mist", "{3}{R}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::object(creatures_you_control())],
            Effect::gain_keyword(Objects::Target(0), Keyword::DoubleStrike),
        )
        .with_text("At the beginning of combat on your turn, target creature you control gains double strike until end of turn."),
    )
}
