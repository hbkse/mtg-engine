use crate::helpers::*;
use crate::ids::HEROIC_RETURN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Heroic Return: This spell costs {2} less to cast if a creature is attacking you.
// Return target creature card from your graveyard to the battlefield. If a Hero enters this way, it enters with two additional +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HEROIC_RETURN, "Heroic Return", "{5}{W}")
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(Condition::AmountAtLeast {
                amount: Amount::Aggregate {
                    over: Objects::Matching(
                        ObjectFilter::creature().attacking_player(ControllerFilter::You),
                    ),
                    what: Aggregate::Count,
                },
                n: 1,
            }),
        })
        .spell(
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::seq(vec![
                // Rules 614.1c / 614.12: judged as it would exist on the battlefield.
                Effect::EntersWithCounters {
                    what: Objects::Target(0),
                    filter: ObjectFilter::permanent().subtype("Hero"),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(2),
                },
                Effect::put_onto_battlefield(Objects::Target(0)),
            ]),
        )
}
