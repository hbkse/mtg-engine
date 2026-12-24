use crate::helpers::*;
use crate::ids::CASE_OF_THE_TRAMPLED_GARDEN;
use mtg_engine_core::ability::{Ability, Keyword::Trample, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Case of the Trampled Garden: When this Case enters, distribute two +1/+1 counters among one or two target creatures you control.
// To solve — Creatures you control have total power 8 or greater. (If unsolved, solve at the beginning of your end step.)
// Solved — Whenever you attack, put a +1/+1 counter on target attacking creature. It gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::case(CASE_OF_THE_TRAMPLED_GARDEN, "Case of the Trampled Garden", "{2}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().you_control().divided_among_at_most(2, 2)],
                Effect::PutCounters {
                    on: Objects::EachTarget,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Listings,
                },
            )
            .with_text("When this Case enters, distribute two +1/+1 counters among one or two target creatures you control."),
        )
        .to_solve(
            "Creatures you control have total power 8 or greater.",
            Condition::AmountAtLeast {
                amount: Amount::Aggregate {
                    over: Objects::Matching(creatures_you_control()),
                    what: Aggregate::TotalPower,
                },
                n: 8,
            },
        )
        .solved(
            Ability::triggered(
                Trigger::attack(Who::You, 1),
                vec![TargetSpec::object(ObjectFilter::creature().attacking())],
                Effect::seq(vec![
                    plus_one_counter_on(Objects::Target(0)),
                    Effect::gain_keyword(Objects::Target(0), Trample),
                ]),
            )
            .with_text("Whenever you attack, put a +1/+1 counter on target attacking creature. It gains trample until end of turn."),
        )
}
