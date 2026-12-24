use crate::helpers::*;
use crate::ids::GUIDING_HYDRA;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Guiding Hydra: This creature enters with X +1/+1 counters on it.
// At the beginning of combat on your turn, you may remove a +1/+1 counter from this creature. If you do, put a +1/+1 counter on each other creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GUIDING_HYDRA, "Guiding Hydra", "{X}{W}", &["Hydra", "Horror"], 1, 0)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::X,
            condition: None,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![],
                Effect::Optional {
                        effect: Box::new(Effect::seq(vec![
                            Effect::RemoveCounters {
                                from: Objects::This,
                                counter: CounterKind::PlusOnePlusOne,
                                count: Amount::Fixed(1),
                            },
                            plus_one_counter(Objects::Matching(creatures_you_control().other())),
                        ])),
                    },
            )
            .with_text("At the beginning of combat on your turn, you may remove a +1/+1 counter from this creature. If you do, put a +1/+1 counter on each other creature you control."),
        )
}
