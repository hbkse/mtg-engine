use crate::ids::DELNEY_STREETWISE_LOOKOUT;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Delney, Streetwise Lookout: Creatures you control with power 2 or less can't be blocked by creatures with power 3 or greater.
// If a triggered ability of a creature you control with power 2 or less triggers, that ability triggers an additional time.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DELNEY_STREETWISE_LOOKOUT,
        "Delney, Streetwise Lookout",
        "{2}{W}",
        &["Human", "Scout"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::creature().you_control().max_power(2),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().min_power(3)),
    }))
    // Rule 603.2d.
    .with_ability(Ability::Static(StaticAbility::triggers_additional_time(
        ObjectFilter::creature().you_control().max_power(2),
    )))
}
