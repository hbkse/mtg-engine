use crate::helpers::*;
use crate::ids::CASE_OF_THE_SHATTERED_PACT;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, CardDestination, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Case of the Shattered Pact: When this Case enters, search your library for a basic land card, reveal it, put it into your hand, then shuffle.
// To solve — There are five colors among permanents you control. (If unsolved, solve at the beginning of your end step.)
// Solved — At the beginning of combat on your turn, target creature you control gains flying, double strike, and vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::case(CASE_OF_THE_SHATTERED_PACT, "Case of the Shattered Pact", "{2}")
        .with_ability(
            Ability::when_enters(search_basic_lands(1, CardDestination::Hand))
                .with_text("When this Case enters, search your library for a basic land card, reveal it, put it into your hand, then shuffle."),
        )
        .to_solve(
            "There are five colors among permanents you control.",
            Condition::AmountAtLeast {
                amount: Amount::Aggregate {
                    over: Objects::Matching(ObjectFilter::permanent().you_control()),
                    what: Aggregate::DistinctColors,
                },
                n: 5,
            },
        )
        .solved(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![TargetSpec::object(creatures_you_control())],
                Effect::seq(vec![
                    Effect::gain_keyword(Objects::Target(0), Flying),
                    Effect::gain_keyword(Objects::Target(0), DoubleStrike),
                    Effect::gain_keyword(Objects::Target(0), Vigilance),
                ]),
            )
            .with_text("At the beginning of combat on your turn, target creature you control gains flying, double strike, and vigilance until end of turn."),
        )
}
