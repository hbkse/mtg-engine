use crate::ids::SKYWATCHER_ADEPT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Skywatcher Adept: Level up {3} ({3}: Put a level counter on this. Level up only as a sorcery.)
// LEVEL 1-2
// 2/2
// Flying
// LEVEL 3+
// 4/2
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYWATCHER_ADEPT,
        "Skywatcher Adept",
        "{U}",
        &["Merfolk", "Wizard"],
        1,
        1,
    )
    .with_ability(Ability::level_up("{3}"))
    .level_band(1, Some(2), 2, 2, vec![Ability::Keyword(Keyword::Flying)])
    .level_band(3, None, 4, 2, vec![Ability::Keyword(Keyword::Flying)])
}
