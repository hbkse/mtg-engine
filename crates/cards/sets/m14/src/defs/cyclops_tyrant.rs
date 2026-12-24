use crate::ids::CYCLOPS_TYRANT;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Cyclops Tyrant: Intimidate (This creature can't be blocked except by artifact creatures and/or creatures that share a color with it.)
// This creature can't block creatures with power 2 or less.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CYCLOPS_TYRANT,
        "Cyclops Tyrant",
        "{5}{R}",
        &["Cyclops"],
        3,
        4,
    )
    .with_keywords(&[Intimidate])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlockCreatures(ObjectFilter::creature().max_power(2)),
    }))
}
