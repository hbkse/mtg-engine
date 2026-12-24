use crate::ids::EXILED_DOOMSAYER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Exiled Doomsayer: All morph costs cost {2} more. (This doesn't affect the cost to cast creature spells face down.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EXILED_DOOMSAYER,
        "Exiled Doomsayer",
        "{1}{W}",
        &["Human", "Cleric"],
        1,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::MorphCostIncrease(2)))
}
