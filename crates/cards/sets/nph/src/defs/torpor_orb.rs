use crate::ids::TORPOR_ORB;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Torpor Orb: Creatures entering don't cause abilities to trigger.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TORPOR_ORB, "Torpor Orb", "{2}").with_ability(Ability::Static(
        StaticAbility::entering_doesnt_trigger(ObjectFilter::creature()),
    ))
}
