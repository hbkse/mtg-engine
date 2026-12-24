use crate::helpers::*;
use crate::ids::JETT_RENO_PROBLEM_SOLVER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Jett Reno, Problem Solver: Whenever Jett Reno becomes tapped, surveil 1. If her power is 4 or greater, instead draw a card.
// Whenever you face a dilemma, put a +1/+1 counter on Jett Reno. (You face a dilemma as you choose one or more modes for a spell or ability.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JETT_RENO_PROBLEM_SOLVER,
        "Jett Reno, Problem Solver",
        "{1}{U}",
        &["Human", "Artificer"],
        1,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![],
            // Her power as the ability resolves (608.2h: as she last
            // existed, if she's gone).
            Effect::if_else(
                Condition::AmountAtLeast {
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    },
                    n: 4,
                },
                Effect::draw(1),
                Effect::surveil(1),
            ),
        )
        .with_text("Whenever Jett Reno becomes tapped, surveil 1. If her power is 4 or greater, instead draw a card."),
    )
    .with_ability(
        // Rule 700.17.
        Ability::triggered(
            Trigger::faces_dilemma(Who::You),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever you face a dilemma, put a +1/+1 counter on Jett Reno."),
    )
}
