use crate::helpers::*;
use crate::ids::PROTEAN_HYDRA;
use mtg_engine_core::ability::{Ability, PreventionAmount, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Protean Hydra: This creature enters with X +1/+1 counters on it.
// If damage would be dealt to this creature, prevent that damage and remove that many +1/+1 counters from it.
// Whenever a +1/+1 counter is removed from this creature, put two +1/+1 counters on it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PROTEAN_HYDRA, "Protean Hydra", "{X}{G}", &["Hydra"], 0, 0)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::X,
            condition: None,
        }))
        // Rules 615.1a / 615.5: "that many" is the damage prevented.
        .with_ability(Ability::Static(StaticAbility::Prevent {
            combat: None,
            to: Some(ObjectFilter::attached_self()),
            to_player: None,
            from: None,
            amount: PreventionAmount::All,
            then: Some(Box::new(Effect::RemoveCounters {
                from: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::EventAmount,
            })),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::a_counter_removed(
                    ObjectFilter::attached_self(),
                    CounterKind::PlusOnePlusOne,
                ),
                vec![],
                at_next_end_step(plus_one(Objects::This, 2)),
            )
            .with_text("Whenever a +1/+1 counter is removed from this creature, put two +1/+1 counters on it at the beginning of the next end step."),
        )
}
