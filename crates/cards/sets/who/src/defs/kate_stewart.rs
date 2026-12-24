use crate::helpers::*;
use crate::ids::KATE_STEWART;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Kate Stewart: Whenever you put one or more time counters on a permanent you control, create a 1/1 white Soldier creature token.
// Whenever Kate Stewart attacks, you may pay {8}. If you do, attacking creatures get +X/+X until end of turn, where X is the number of time counters among permanents you control.
pub fn card() -> CardDefinition {
    let time_counters = || Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::permanent().you_control()),
        what: Aggregate::TotalCounters(CounterKind::time()),
    };
    CardDefinition::creature(
        KATE_STEWART,
        "Kate Stewart",
        "{1}{U}{R}{W}",
        &["Human", "Scientist"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::counters_put(
                ObjectFilter::permanent().you_control(),
                CounterKind::time(),
                Who::You,
            ),
            vec![],
            Effect::create_tokens(token("who", token_ids::SOLDIER_1_1_WHITE), 1),
        )
        .with_text("Whenever you put one or more time counters on a permanent you control, create a 1/1 white Soldier creature token."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{8}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::Pump {
                    what: Objects::Matching(ObjectFilter::creature().attacking()),
                    power: time_counters(),
                    toughness: time_counters(),
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever Kate Stewart attacks, you may pay {8}. If you do, attacking creatures get +X/+X until end of turn, where X is the number of time counters among permanents you control."),
    )
}
