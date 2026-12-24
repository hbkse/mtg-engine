use crate::helpers::*;
use crate::ids::SPIKE_WEAVER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Spike Weaver: This creature enters with three +1/+1 counters on it.
// {2}, Remove a +1/+1 counter from this creature: Put a +1/+1 counter on target creature.
// {1}, Remove a +1/+1 counter from this creature: Prevent all combat damage that would be dealt this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPIKE_WEAVER, "Spike Weaver", "{2}{G}{G}", &["Spike"], 0, 0)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(3),
            condition: None,
        }))
        .with_ability(spike_counter_move())
        // Rules 615.1a, 611.2c.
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
                Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
                    combat: Some(true),
                    to: None,
                    to_player: None,
                    from: None,
                    amount: Default::default(),
                    then: None,
                })]),
            )
            .with_text("{1}, Remove a +1/+1 counter from this creature: Prevent all combat damage that would be dealt this turn."),
        )
}
