use crate::ids::YOUNG_WEI_RECRUITS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Young Wei Recruits: This creature can't block.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YOUNG_WEI_RECRUITS,
        "Young Wei Recruits",
        "{1}{B}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
}
