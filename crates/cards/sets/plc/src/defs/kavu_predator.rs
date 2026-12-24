use crate::ids::KAVU_PREDATOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Kavu Predator: Trample
// Whenever an opponent gains life, put that many +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KAVU_PREDATOR, "Kavu Predator", "{1}{G}", &["Kavu"], 2, 2)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::gains_life(Who::Opponent, false),
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::EventAmount,
                },
            )
            .with_text(
                "Whenever an opponent gains life, put that many +1/+1 counters on this creature.",
            ),
        )
}
