use crate::helpers::*;
use crate::ids::SPIKE_HATCHER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Spike Hatcher: This creature enters with six +1/+1 counters on it.
// {2}, Remove a +1/+1 counter from this creature: Put a +1/+1 counter on target creature.
// {1}, Remove a +1/+1 counter from this creature: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPIKE_HATCHER, "Spike Hatcher", "{6}{G}", &["Spike"], 0, 0)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(6),
            condition: None,
        }))
        .with_ability(spike_counter_move())
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}"),
                    Cost::RemoveCounters {
                        counter: CounterKind::PlusOnePlusOne,
                        count: 1,
                    },
                ],
                vec![],
                Effect::regenerate(Objects::This),
            )
            .with_text("{1}, Remove a +1/+1 counter from this creature: Regenerate this creature."),
        )
}
