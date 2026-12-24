use crate::ids::COALITION_SKYKNIGHT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Coalition Skyknight: Flying
// Enlist (As this creature attacks, you may tap a nonattacking creature you control without summoning sickness. When you do, add its power to this creature's until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COALITION_SKYKNIGHT,
        "Coalition Skyknight",
        "{3}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::enlist())
}
