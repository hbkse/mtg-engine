use crate::ids::HALIMAR_WAVEWATCH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Halimar Wavewatch: Level up {2} ({2}: Put a level counter on this. Level up only as a sorcery.)
// LEVEL 1-4
// 0/6
// LEVEL 5+
// 6/6
// Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HALIMAR_WAVEWATCH,
        "Halimar Wavewatch",
        "{1}{U}",
        &["Merfolk", "Soldier"],
        0,
        3,
    )
    .with_ability(Ability::level_up("{2}"))
    .level_band(1, Some(4), 0, 6, vec![])
    .level_band(5, None, 6, 6, vec![Ability::Keyword(Keyword::Islandwalk)])
}
