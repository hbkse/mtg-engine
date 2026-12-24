use crate::ids::HUNGERING_HYDRA;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Hungering Hydra: This creature enters with X +1/+1 counters on it.
// This creature can't be blocked by more than one creature.
// Whenever this creature is dealt damage, put that many +1/+1 counters on it. (It must survive the damage to get the counters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HUNGERING_HYDRA,
        "Hungering Hydra",
        "{X}{G}",
        &["Hydra"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::X,
        condition: None,
    }))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::MaxBlockers(1),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::EventAmount,
            },
        )
        .with_text("Whenever this creature is dealt damage, put that many +1/+1 counters on it."),
    )
}
