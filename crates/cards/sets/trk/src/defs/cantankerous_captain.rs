use crate::helpers::*;
use crate::ids::CANTANKEROUS_CAPTAIN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Cantankerous Captain: At the beginning of combat on your turn, target creature you control gets +1/+0 until end of turn. Then that creature gains menace until end of turn if creatures you control have total power 8 or greater. (It can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CANTANKEROUS_CAPTAIN,
        "Cantankerous Captain",
        "{2}{R}",
        &["Tellarite", "Officer"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::object(creatures_you_control())],
            Effect::seq(vec![
                Effect::pump(0, 1, 0),
                // Judged as it resolves, after the +1/+0.
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::Aggregate {
                            over: Objects::Matching(creatures_you_control()),
                            what: Aggregate::TotalPower,
                        },
                        n: 8,
                    },
                    Effect::gain_keyword(Objects::Target(0), Keyword::Menace),
                ),
            ]),
        )
        .with_text("At the beginning of combat on your turn, target creature you control gets +1/+0 until end of turn. Then that creature gains menace until end of turn if creatures you control have total power 8 or greater."),
    )
}
