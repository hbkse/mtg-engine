use crate::helpers::*;
use crate::ids::CLOSING_STATEMENT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Closing Statement: This spell costs {2} less to cast during your end step.
// Destroy target creature or planeswalker you don't control. Put a +1/+1 counter on up to one target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CLOSING_STATEMENT, "Closing Statement", "{3}{W}{B}")
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(Condition::All(vec![
                Condition::YourTurn,
                Condition::DuringStep(Step::End),
            ])),
        })
        .spell(
            vec![
                TargetSpec::object(creature_or_planeswalker().opponent_controls()),
                TargetSpec::object(creatures_you_control()).up_to(Amount::Fixed(1)),
            ],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                plus_one(Objects::Target(1), 1),
            ]),
        )
}
