use crate::helpers::*;
use crate::ids::AGENT_OF_MASKS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::turn::Step;

// Agent of Masks: At the beginning of your upkeep, each opponent loses 1 life. You gain life equal to the life lost this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AGENT_OF_MASKS,
        "Agent of Masks",
        "{3}{W}{B}",
        &["Human", "Advisor"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::You),
            vec![],
            Effect::seq(vec![
                lose(1, PlayerRef::EachOpponent).named("life"),
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::named("life"),
                },
            ]),
        )
        .with_text("At the beginning of your upkeep, each opponent loses 1 life. You gain life equal to the life lost this way."),
    )
}
