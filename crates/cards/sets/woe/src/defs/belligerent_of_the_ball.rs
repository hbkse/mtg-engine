use crate::helpers::*;
use crate::ids::BELLIGERENT_OF_THE_BALL;
use mtg_engine_core::ability::Keyword::Menace;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Belligerent of the Ball: Celebration — At the beginning of combat on your turn, if two or more nonland permanents entered the battlefield under your control this turn, target creature you control gets +1/+0 and gains menace until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BELLIGERENT_OF_THE_BALL,
        "Belligerent of the Ball",
        "{2}{R}",
        &["Ogre", "Warrior"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            celebration(),
            vec![TargetSpec::object(creatures_you_control())],
            Effect::seq(vec![
                Effect::pump(0, 1, 0),
                Effect::gain_keyword(Objects::Target(0), Menace),
            ]),
        )
        .with_text("Celebration — At the beginning of combat on your turn, if two or more nonland permanents entered the battlefield under your control this turn, target creature you control gets +1/+0 and gains menace until end of turn."),
    )
}
