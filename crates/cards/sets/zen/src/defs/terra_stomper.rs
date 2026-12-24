use crate::ids::TERRA_STOMPER;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Terra Stomper: This spell can't be countered.
// Trample (This creature can deal excess combat damage to the player or planeswalker it's attacking.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TERRA_STOMPER,
        "Terra Stomper",
        "{3}{G}{G}{G}",
        &["Beast"],
        8,
        8,
    )
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )))
    .with_keywords(&[Trample])
}
