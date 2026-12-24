use crate::helpers::*;
use crate::ids::REPULSIVE_MUTATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Repulsive Mutation: Put X +1/+1 counters on target creature you control. Then counter up to one target spell unless its controller pays mana equal to the greatest power among creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REPULSIVE_MUTATION, "Repulsive Mutation", "{X}{G}{U}").spell(
        vec![
            TargetSpec::object(creatures_you_control()),
            TargetSpec::spell().optional(),
        ],
        Effect::seq(vec![
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::X,
            },
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(1),
                cost: ResolutionCost::ManaAmount {
                    amount: Amount::Aggregate {
                        over: Objects::Matching(creatures_you_control()),
                        what: Aggregate::GreatestPower,
                    },
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(1))),
            },
        ]),
    )
}
