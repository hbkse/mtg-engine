use crate::ids::NIRKANA_CUTTHROAT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Nirkana Cutthroat: Level up {2}{B} ({2}{B}: Put a level counter on this. Level up only as a sorcery.)
// LEVEL 1-2
// 4/3
// Deathtouch
// LEVEL 3+
// 5/4
// First strike, deathtouch
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIRKANA_CUTTHROAT,
        "Nirkana Cutthroat",
        "{2}{B}",
        &["Vampire", "Warrior"],
        3,
        2,
    )
    .with_ability(Ability::level_up("{2}{B}"))
    .level_band(
        1,
        Some(2),
        4,
        3,
        vec![Ability::Keyword(Keyword::Deathtouch)],
    )
    .level_band(
        3,
        None,
        5,
        4,
        vec![
            Ability::Keyword(Keyword::FirstStrike),
            Ability::Keyword(Keyword::Deathtouch),
        ],
    )
}
