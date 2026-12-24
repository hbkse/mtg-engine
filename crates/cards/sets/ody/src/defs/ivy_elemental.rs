use crate::ids::IVY_ELEMENTAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Ivy Elemental: This creature enters with X +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IVY_ELEMENTAL,
        "Ivy Elemental",
        "{X}{G}",
        &["Elemental"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::X,
        condition: None,
    }))
}
