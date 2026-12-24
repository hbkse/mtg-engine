use crate::ids::STAFF_OF_THE_AGES;
use mtg_engine_core::ability::{Ability, Evasion, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Staff of the Ages: Creatures with landwalk abilities can be blocked as though they didn't have those abilities.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(STAFF_OF_THE_AGES, "Staff of the Ages", "{3}").with_ability(
        // Rules 509.1b / 702.14c: every kind of landwalk.
        Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::creature(),
            restriction: Restriction::BlockAsThoughAttackersLacked(Evasion::Landwalk),
        }),
    )
}
