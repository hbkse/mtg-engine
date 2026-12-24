use crate::ids::ULVENWALD_BEAR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Ulvenwald Bear: Morbid — When this creature enters, if a creature died this turn, put two +1/+1 counters on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ULVENWALD_BEAR, "Ulvenwald Bear", "{2}{G}", &["Bear"], 2, 2).with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::creature_died_this_turn(),
            vec![TargetSpec::creature()],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(2),
            },
        )
        .with_text("Morbid — When this creature enters, if a creature died this turn, put two +1/+1 counters on target creature."),
    )
}
