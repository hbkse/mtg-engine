use crate::ids::KHABAL_GHOUL;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::turn::Step;

// Khabál Ghoul: At the beginning of each end step, put a +1/+1 counter on this creature for each creature that died this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KHABAL_GHOUL, "Khabál Ghoul", "{2}{B}", &["Zombie"], 1, 1)
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::End, Who::Any),
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::creatures_died_this_turn(),
                },
            )
            .with_text("At the beginning of each end step, put a +1/+1 counter on this creature for each creature that died this turn."),
        )
}
