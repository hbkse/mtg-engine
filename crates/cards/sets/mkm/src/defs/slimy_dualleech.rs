use crate::helpers::creatures_you_control;
use crate::ids::SLIMY_DUALLEECH;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Slimy Dualleech: At the beginning of combat on your turn, target creature you control with power 2 or less gets +1/+0 and gains deathtouch until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SLIMY_DUALLEECH, "Slimy Dualleech", "{3}{B}", &["Leech"], 2, 4)
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![TargetSpec::object(creatures_you_control().max_power(2))],
                Effect::seq(vec![
                    Effect::pump(0, 1, 0),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Deathtouch),
                ]),
            )
            .with_text("At the beginning of combat on your turn, target creature you control with power 2 or less gets +1/+0 and gains deathtouch until end of turn."),
        )
}
