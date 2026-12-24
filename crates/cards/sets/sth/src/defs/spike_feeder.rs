use crate::helpers::*;
use crate::ids::SPIKE_FEEDER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spike Feeder: This creature enters with two +1/+1 counters on it.
// {2}, Remove a +1/+1 counter from this creature: Put a +1/+1 counter on target creature.
// Remove a +1/+1 counter from this creature: You gain 2 life.
pub fn card() -> CardDefinition {
    let remove = || Cost::RemoveCounters {
        counter: CounterKind::PlusOnePlusOne,
        count: 1,
    };
    CardDefinition::creature(SPIKE_FEEDER, "Spike Feeder", "{1}{G}{G}", &["Spike"], 0, 0)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(2),
            condition: None,
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), remove()],
                vec![TargetSpec::creature()],
                plus_counter(0),
            )
            .with_text("{2}, Remove a +1/+1 counter from this creature: Put a +1/+1 counter on target creature."),
        )
        .with_ability(
            Ability::activated(vec![remove()], vec![], Effect::gain_life(2))
                .with_text("Remove a +1/+1 counter from this creature: You gain 2 life."),
        )
}
