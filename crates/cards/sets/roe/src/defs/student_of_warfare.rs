use crate::ids::STUDENT_OF_WARFARE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Student of Warfare: Level up {W} ({W}: Put a level counter on this. Level up only as a sorcery.)
// LEVEL 2-6
// 3/3
// First strike
// LEVEL 7+
// 4/4
// Double strike
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STUDENT_OF_WARFARE,
        "Student of Warfare",
        "{W}",
        &["Human", "Knight"],
        1,
        1,
    )
    .with_ability(Ability::level_up("{W}"))
    .level_band(
        2,
        Some(6),
        3,
        3,
        vec![Ability::Keyword(Keyword::FirstStrike)],
    )
    .level_band(7, None, 4, 4, vec![Ability::Keyword(Keyword::DoubleStrike)])
}
