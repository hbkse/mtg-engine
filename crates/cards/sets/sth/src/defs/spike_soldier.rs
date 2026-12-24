use crate::helpers::*;
use crate::ids::SPIKE_SOLDIER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Spike Soldier: This creature enters with three +1/+1 counters on it.
// {2}, Remove a +1/+1 counter from this creature: Put a +1/+1 counter on target creature.
// Remove a +1/+1 counter from this creature: This creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIKE_SOLDIER,
        "Spike Soldier",
        "{2}{G}{G}",
        &["Spike", "Soldier"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(3),
        condition: None,
    }))
    .with_ability(spike_counter_move())
    .with_ability(
        Ability::activated(
            vec![Cost::RemoveCounters {
                counter: CounterKind::PlusOnePlusOne,
                count: 1,
            }],
            vec![],
            Effect::pump_self(2, 2),
        )
        .with_text("Remove a +1/+1 counter from this creature: This creature gets +2/+2 until end of turn."),
    )
}
