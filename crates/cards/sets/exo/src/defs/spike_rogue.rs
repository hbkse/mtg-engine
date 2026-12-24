use crate::helpers::*;
use crate::ids::SPIKE_ROGUE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Spike Rogue: This creature enters with two +1/+1 counters on it.
// {2}, Remove a +1/+1 counter from this creature: Put a +1/+1 counter on target creature.
// {2}, Remove a +1/+1 counter from a creature you control: Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPIKE_ROGUE, "Spike Rogue", "{1}{G}{G}", &["Spike"], 0, 0)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(2),
            condition: None,
        }))
        .with_ability(spike_counter_move())
        .with_ability(
            Ability::activated(
                vec![
                    mana("{2}"),
                    Cost::remove_counters_from(creatures_you_control(), CounterKind::PlusOnePlusOne, 1),
                ],
                vec![],
                Effect::plus_one_counters_on_self(1),
            )
            .with_text("{2}, Remove a +1/+1 counter from a creature you control: Put a +1/+1 counter on this creature."),
        )
}
