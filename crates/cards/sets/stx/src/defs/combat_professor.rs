use crate::helpers::*;
use crate::ids::COMBAT_PROFESSOR;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Flying, Vigilance},
    Trigger, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Combat Professor: Flying
// At the beginning of combat on your turn, target creature you control gets +1/+0 and gains vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COMBAT_PROFESSOR,
        "Combat Professor",
        "{3}{W}",
        &["Bird", "Cleric"],
        2,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::object(creatures_you_control())],
            Effect::seq(vec![
                Effect::pump(0, 1, 0),
                Effect::gain_keyword(Objects::Target(0), Vigilance),
            ]),
        )
        .with_text("At the beginning of combat on your turn, target creature you control gets +1/+0 and gains vigilance until end of turn."),
    )
}
