use crate::helpers::*;
use crate::ids::OUROBOROID;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::turn::Step;

// Ouroboroid: At the beginning of combat on your turn, put X +1/+1 counters on each creature you control, where X is this creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OUROBOROID, "Ouroboroid", "{2}{G}{G}", &["Plant", "Wurm"], 1, 3)
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![],
                Effect::PutCounters {
                    on: Objects::Matching(creatures_you_control()),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    },
                },
            )
            .with_text("At the beginning of combat on your turn, put X +1/+1 counters on each creature you control, where X is this creature's power."),
        )
}
