use crate::helpers::*;
use crate::ids::HARRIED_DRONESMITH;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Haste, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::turn::Step;

// Harried Dronesmith: At the beginning of combat on your turn, create a 1/1 colorless Thopter artifact creature token with flying. It gains haste until end of turn. Sacrifice it at the beginning of your next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HARRIED_DRONESMITH,
        "Harried Dronesmith",
        "{3}{R}",
        &["Human", "Artificer"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("mkm", token_ids::THOPTER_1_1_COLORLESS), 1).named("created"),
                Effect::gain_keyword(Objects::named("created"), Haste),
                // Rule 603.7c: the delayed trigger follows the token.
                Effect::Delayed {
                    at: DelayedAt::NextTime(Box::new(Trigger::your_end_step())),
                    effect: Box::new(Effect::sacrifice(Objects::named("created"))),
                    targets: vec![],
                    this_turn: false,
                },
            ]),
        )
        .with_text("At the beginning of combat on your turn, create a 1/1 colorless Thopter artifact creature token with flying. It gains haste until end of turn. Sacrifice it at the beginning of your next end step."),
    )
}
