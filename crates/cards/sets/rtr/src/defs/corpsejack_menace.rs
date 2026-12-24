use crate::helpers::*;
use crate::ids::CORPSEJACK_MENACE;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::object::CounterKind;

// Corpsejack Menace: If one or more +1/+1 counters would be put on a creature you control, twice that many +1/+1 counters are put on it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CORPSEJACK_MENACE,
        "Corpsejack Menace",
        "{2}{B}{G}",
        &["Fungus"],
        4,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::counters_put(
            creatures_you_control(),
            Some(CounterKind::PlusOnePlusOne),
            Who::Any,
        ),
        instead: Instead::Double,
    }))
}
