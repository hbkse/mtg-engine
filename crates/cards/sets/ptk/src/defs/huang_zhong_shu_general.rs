use crate::ids::HUANG_ZHONG_SHU_GENERAL;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Huang Zhong, Shu General: Huang Zhong can't be blocked by more than one creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HUANG_ZHONG_SHU_GENERAL,
        "Huang Zhong, Shu General",
        "{2}{W}{W}",
        &["Human", "Soldier"],
        2,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::MaxBlockers(1),
    }))
}
