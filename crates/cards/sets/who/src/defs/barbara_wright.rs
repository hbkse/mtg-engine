use crate::helpers::*;
use crate::ids::BARBARA_WRIGHT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Barbara Wright: History Teacher — Sagas you control have read ahead. (As a Saga enters, choose a chapter and start with that many lore counters. Skipped chapters don't trigger.)
// Doctor's companion (You can have two commanders if the other is the Doctor.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BARBARA_WRIGHT,
        "Barbara Wright",
        "{1}{W}",
        &["Human", "Advisor"],
        1,
        3,
    )
    .legendary()
    // Rules 702.155b / 614.12: a Saga entering under your control has it as
    // it would exist on the battlefield.
    .with_ability(have(
        ObjectFilter::permanent().subtype("Saga").you_control(),
        Ability::read_ahead(),
    ))
    .with_keywords(&[Keyword::DoctorsCompanion])
}
