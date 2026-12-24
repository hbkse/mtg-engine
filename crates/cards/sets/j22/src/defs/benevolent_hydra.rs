use crate::helpers::*;
use crate::ids::BENEVOLENT_HYDRA;
use mtg_engine_core::ability::{Ability, Cost, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Benevolent Hydra: This creature enters with X +1/+1 counters on it.
// If one or more +1/+1 counters would be put on another creature you control, that many plus one +1/+1 counters are put on it instead.
// {T}, Remove a +1/+1 counter from this creature: Put a +1/+1 counter on another target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BENEVOLENT_HYDRA, "Benevolent Hydra", "{X}{G}{G}", &["Hydra"], 1, 1)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::X,
            condition: None,
        }))
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::counters_put(
                creatures_you_control().other(),
                Some(CounterKind::PlusOnePlusOne),
                Who::Any,
            ),
            instead: Instead::plus(1),
        }))
        .with_ability(Ability::activated(
            vec![Cost::Tap, Cost::RemoveCounters { counter: CounterKind::PlusOnePlusOne, count: 1 }],
            vec![TargetSpec::object(creatures_you_control().other())],
            plus_one_counter(Objects::Target(0)),
        ).with_text("{T}, Remove a +1/+1 counter from this creature: Put a +1/+1 counter on another target creature you control."))
}
