use crate::ids::MINDLOCK_ORB;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;

// Mindlock Orb: Players can't search libraries.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MINDLOCK_ORB, "Mindlock Orb", "{3}{U}").with_ability(Ability::Static(
        StaticAbility::cant_search_libraries(Who::Any),
    ))
}
