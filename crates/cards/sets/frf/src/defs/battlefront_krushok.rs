use crate::helpers::*;
use crate::ids::BATTLEFRONT_KRUSHOK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Battlefront Krushok: This creature can't be blocked by more than one creature.
// Each creature you control with a +1/+1 counter on it can't be blocked by more than one creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BATTLEFRONT_KRUSHOK,
        "Battlefront Krushok",
        "{4}{G}",
        &["Beast"],
        3,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::MaxBlockers(1),
    }))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: creatures_you_control().with_counter(CounterKind::PlusOnePlusOne),
        restriction: Restriction::MaxBlockers(1),
    }))
}
