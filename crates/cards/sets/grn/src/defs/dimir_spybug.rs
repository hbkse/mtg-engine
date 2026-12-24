use crate::ids::DIMIR_SPYBUG;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Dimir Spybug: Flying
// Menace (This creature can't be blocked except by two or more creatures.)
// Whenever you surveil, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DIMIR_SPYBUG, "Dimir Spybug", "{U}{B}", &["Insect"], 1, 1)
        .with_keywords(&[Keyword::Flying, Keyword::Menace])
        .with_ability(
            Ability::triggered(
                Trigger::surveils(Who::You),
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                },
            )
            .with_text("Whenever you surveil, put a +1/+1 counter on this creature."),
        )
}
