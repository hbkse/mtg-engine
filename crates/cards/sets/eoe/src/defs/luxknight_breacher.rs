use crate::helpers::*;
use crate::ids::LUXKNIGHT_BREACHER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Luxknight Breacher: This creature enters with a +1/+1 counter on it for each other creature and/or artifact you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LUXKNIGHT_BREACHER,
        "Luxknight Breacher",
        "{3}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    // Rule 614.1c.
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: count(artifact_or_creature().you_control().other()),
        condition: None,
    }))
}
