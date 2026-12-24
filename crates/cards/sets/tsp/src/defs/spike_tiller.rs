use crate::helpers::*;
use crate::ids::SPIKE_TILLER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spike Tiller: This creature enters with three +1/+1 counters on it.
// {2}, Remove a +1/+1 counter from this creature: Put a +1/+1 counter on target creature.
// {2}, Remove a +1/+1 counter from this creature: Target land becomes a 2/2 creature that's still a land. Put a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    let costs = || {
        vec![
            Cost::Mana(cost("{2}")),
            Cost::RemoveCounters {
                counter: CounterKind::PlusOnePlusOne,
                count: 1,
            },
        ]
    };
    CardDefinition::creature(SPIKE_TILLER, "Spike Tiller", "{3}{G}{G}", &["Spike"], 0, 0)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(3),
            condition: None,
        }))
        .with_ability(
            Ability::activated(costs(), vec![TargetSpec::creature()], plus_counter(0))
                .with_text("{2}, Remove a +1/+1 counter from this creature: Put a +1/+1 counter on target creature."),
        )
        .with_ability(
            Ability::activated(
                costs(),
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Land),
                )],
                Effect::seq(vec![
                    // Rule 205.1b: a creature in addition to being a land; no duration.
                    Effect::Continuous {
                        what: Objects::Target(0),
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_types: vec![CardType::Creature],
                            set_base_pt: Some((2, 2)),
                            ..Default::default()
                        }),
                        until_end_of_turn: false,
                    },
                    plus_counter(0),
                ]),
            )
            .with_text("{2}, Remove a +1/+1 counter from this creature: Target land becomes a 2/2 creature that's still a land. Put a +1/+1 counter on it."),
        )
}
