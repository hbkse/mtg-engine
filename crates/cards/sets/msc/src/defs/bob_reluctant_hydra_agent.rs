use crate::helpers::*;
use crate::ids::BOB_RELUCTANT_HYDRA_AGENT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Bob, Reluctant HYDRA Agent: Whenever Bob attacks alone, return him to his owner's hand. If you do, each opponent loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOB_RELUCTANT_HYDRA_AGENT,
        "Bob, Reluctant HYDRA Agent",
        "{1}{B}",
        &["Human", "Coward", "Villain"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::attacks_alone(ObjectFilter::attached_self()),
            vec![],
            Effect::seq(vec![
                // Rule 400.7: only while he's still the permanent that attacked.
                Effect::ReturnToHand(Objects::Matching(ObjectFilter::attached_self()))
                    .named("returned"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("returned"),
                        n: 1,
                    },
                    drain(2),
                ),
            ]),
        )
        .with_text("Whenever Bob attacks alone, return him to his owner's hand. If you do, each opponent loses 2 life and you gain 2 life."),
    )
}
