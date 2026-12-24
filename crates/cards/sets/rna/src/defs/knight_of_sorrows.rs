use crate::ids::KNIGHT_OF_SORROWS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Knight of Sorrows: This creature can block an additional creature each combat.
// Afterlife 1 (When this creature dies, create a 1/1 white and black Spirit creature token with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KNIGHT_OF_SORROWS,
        "Knight of Sorrows",
        "{4}{W}",
        &["Human", "Knight"],
        3,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::block_additional(1),
    }))
    .with_ability(Ability::afterlife(1))
}
