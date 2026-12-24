use crate::ids::CARAVAN_ESCORT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Caravan Escort: Level up {2} ({2}: Put a level counter on this. Level up only as a sorcery.)
// LEVEL 1-4
// 2/2
// LEVEL 5+
// 5/5
// First strike
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CARAVAN_ESCORT,
        "Caravan Escort",
        "{W}",
        &["Human", "Knight"],
        1,
        1,
    )
    .with_ability(Ability::level_up("{2}"))
    .level_band(1, Some(4), 2, 2, vec![])
    .level_band(5, None, 5, 5, vec![Ability::Keyword(Keyword::FirstStrike)])
}
