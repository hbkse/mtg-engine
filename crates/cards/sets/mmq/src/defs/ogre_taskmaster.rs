use crate::ids::OGRE_TASKMASTER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Ogre Taskmaster: This creature can't block.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OGRE_TASKMASTER,
        "Ogre Taskmaster",
        "{3}{R}",
        &["Ogre"],
        4,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
}
