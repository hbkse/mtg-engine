use crate::ids::DEMOLITION_STOMPER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Demolition Stomper: This Vehicle can't be blocked by creatures with power 2 or less.
// Crew 5 (Tap any number of creatures you control with total power 5 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DEMOLITION_STOMPER, "Demolition Stomper", "{6}")
        .with_subtypes(&["Vehicle"])
        .with_pt(10, 7)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power(2)),
        }))
        .with_ability(Ability::crew(5))
}
