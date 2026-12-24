use crate::helpers::*;
use crate::ids::FIREGLASS_MENTOR;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, PlayUntil};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::turn::Step;

// Fireglass Mentor: At the beginning of your second main phase, if an opponent lost life this turn, exile the top two cards of your library. Choose one of them. Until end of turn, you may play that card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIREGLASS_MENTOR,
        "Fireglass Mentor",
        "{B}{R}",
        &["Lizard", "Warlock"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered_if(
            // Rule 505.1a: the first postcombat main phase is the second main
            // phase, a later one isn't.
            Trigger::On(
                EventFilter::new(EventKind::StepBegan)
                    .with(EventPredicate::Step(Step::PostcombatMain))
                    .by(Who::You)
                    .with(EventPredicate::Nth(1)),
            ),
            Condition::opponent_lost_life_this_turn(),
            vec![],
            may_play_top(2, Some(1), PlayUntil::EndOfTurn),
        )
        .with_text("At the beginning of your second main phase, if an opponent lost life this turn, exile the top two cards of your library. Choose one of them. Until end of turn, you may play that card."),
    )
}
