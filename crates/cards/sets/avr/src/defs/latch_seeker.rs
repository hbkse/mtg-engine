use crate::ids::LATCH_SEEKER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Latch Seeker: This creature can't be blocked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LATCH_SEEKER, "Latch Seeker", "{1}{U}{U}", &["Spirit"], 3, 1)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlocked,
        }))
}
