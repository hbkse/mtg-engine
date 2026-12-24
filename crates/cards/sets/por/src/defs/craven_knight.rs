use crate::ids::CRAVEN_KNIGHT;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Craven Knight: This creature can't block.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRAVEN_KNIGHT,
        "Craven Knight",
        "{1}{B}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
}
