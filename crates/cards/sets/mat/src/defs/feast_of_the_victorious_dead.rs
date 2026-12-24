use crate::helpers::*;
use crate::ids::FEAST_OF_THE_VICTORIOUS_DEAD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Feast of the Victorious Dead: At the beginning of your end step, if one or more creatures died this turn, you gain that much life and distribute that many +1/+1 counters among any number of creatures you control.
pub fn card() -> CardDefinition {
    let died = || Amount::count_this_turn(EventFilter::dies(ObjectFilter::creature()));
    CardDefinition::enchantment(
        FEAST_OF_THE_VICTORIOUS_DEAD,
        "Feast of the Victorious Dead",
        "{W}{B}",
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::AmountAtLeast {
                amount: died(),
                n: 1,
            },
            vec![],
            Effect::seq(vec![
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: died(),
                },
                Effect::DistributeCounters {
                    among: creatures_you_control(),
                    counter: CounterKind::PlusOnePlusOne,
                    count: died(),
                },
            ]),
        )
        .with_text("At the beginning of your end step, if one or more creatures died this turn, you gain that much life and distribute that many +1/+1 counters among any number of creatures you control."),
    )
}
