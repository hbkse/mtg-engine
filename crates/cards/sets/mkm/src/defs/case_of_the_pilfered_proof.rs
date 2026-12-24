use crate::helpers::*;
use crate::ids::CASE_OF_THE_PILFERED_PROOF;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Case of the Pilfered Proof: Whenever a Detective you control enters or is turned face up, put a +1/+1 counter on it.
// To solve — You control three or more Detectives. (If unsolved, solve at the beginning of your end step.)
// Solved — If one or more tokens would be created under your control, those tokens plus a Clue token are created instead. (It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    let detective = || ObjectFilter::permanent().subtype("Detective").you_control();
    CardDefinition::case(
        CASE_OF_THE_PILFERED_PROOF,
        "Case of the Pilfered Proof",
        "{1}{W}",
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::enters(detective()),
                Trigger::On(EventFilter::new(EventKind::TurnedFaceUp).object(detective())),
            ]),
            vec![],
            plus_one_counter_on(Objects::Triggering),
        )
        .with_text("Whenever a Detective you control enters or is turned face up, put a +1/+1 counter on it."),
    )
    .to_solve(
        "You control three or more Detectives.",
        Condition::AmountAtLeast {
            amount: count(ObjectFilter::permanent().subtype("Detective").you_control()),
            n: 3,
        },
    )
    // Rules 614.1a, 111.1.
    .solved(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::TokensCreated {
            by: Who::You,
            what: None,
        },
        instead: Instead::AlsoCreateToken(Box::new(token("mkm", token_ids::CLUE))),
    }))
}
