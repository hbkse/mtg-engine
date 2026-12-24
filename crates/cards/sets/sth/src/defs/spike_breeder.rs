use crate::helpers::*;
use crate::ids::SPIKE_BREEDER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Spike Breeder: This creature enters with three +1/+1 counters on it.
// {2}, Remove a +1/+1 counter from this creature: Put a +1/+1 counter on target creature.
// {2}, Remove a +1/+1 counter from this creature: Create a 1/1 green Spike creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPIKE_BREEDER, "Spike Breeder", "{3}{G}", &["Spike"], 0, 0)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(3),
            condition: None,
        }))
        .with_ability(spike_counter_move())
        .with_ability(
            Ability::activated(
                vec![
                    mana("{2}"),
                    Cost::RemoveCounters {
                        counter: CounterKind::PlusOnePlusOne,
                        count: 1,
                    },
                ],
                vec![],
                Effect::create_tokens(
                    CardDefinition::creature_token("Spike", &[Color::Green], &["Spike"], 1, 1),
                    1,
                ),
            )
            .with_text("{2}, Remove a +1/+1 counter from this creature: Create a 1/1 green Spike creature token."),
        )
}
