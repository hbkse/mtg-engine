use crate::helpers::*;
use crate::ids::PIPSQUEAK_REBEL_STRONGARM;
use mtg_engine_core::ability::{Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Pipsqueak, Rebel Strongarm: Pipsqueak can't attack alone unless he has a +1/+1 counter on him.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PIPSQUEAK_REBEL_STRONGARM,
        "Pipsqueak, Rebel Strongarm",
        "{2}{W}",
        &["Human", "Rebel", "Ally"],
        4,
        4,
    )
    .legendary()
    .with_ability(self_static(
        Condition::Not(Box::new(Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::attached_self().with_counter(CounterKind::PlusOnePlusOne),
        })),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::cant_attack_alone(),
        },
    ))
}
