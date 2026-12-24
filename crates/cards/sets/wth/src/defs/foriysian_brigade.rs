use crate::ids::FORIYSIAN_BRIGADE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Foriysian Brigade: This creature can block an additional creature each combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FORIYSIAN_BRIGADE,
        "Foriysian Brigade",
        "{3}{W}",
        &["Human", "Soldier"],
        2,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::block_additional(1),
    }))
}
