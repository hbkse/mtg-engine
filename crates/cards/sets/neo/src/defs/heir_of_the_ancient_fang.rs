use crate::helpers::*;
use crate::ids::HEIR_OF_THE_ANCIENT_FANG;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Heir of the Ancient Fang: This creature enters with a +1/+1 counter on it if you control a modified creature. (Equipment, Auras you control, and counters are modifications.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEIR_OF_THE_ANCIENT_FANG,
        "Heir of the Ancient Fang",
        "{2}{G}",
        &["Snake", "Samurai"],
        2,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: Some(control_at_least(ObjectFilter::creature().modified(true), 1)),
    }))
}
