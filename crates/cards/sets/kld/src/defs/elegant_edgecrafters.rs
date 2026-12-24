use crate::ids::ELEGANT_EDGECRAFTERS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::{Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Elegant Edgecrafters: This creature can't be blocked by creatures with power 2 or less.
// Fabricate 2 (When this creature enters, put two +1/+1 counters on it or create two 1/1 colorless Servo artifact creature tokens.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELEGANT_EDGECRAFTERS,
        "Elegant Edgecrafters",
        "{4}{G}{G}",
        &["Elf", "Artificer"],
        3,
        4,
    )
    .with_ability(Ability::fabricate(2))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power(2)),
    }))
}
