use crate::ids::KNIGHT_OF_CLIFFHAVEN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Knight of Cliffhaven: Level up {3} ({3}: Put a level counter on this. Level up only as a sorcery.)
// LEVEL 1-3
// 2/3
// Flying
// LEVEL 4+
// 4/4
// Flying, vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KNIGHT_OF_CLIFFHAVEN,
        "Knight of Cliffhaven",
        "{1}{W}",
        &["Kor", "Knight"],
        2,
        2,
    )
    .with_ability(Ability::level_up("{3}"))
    .level_band(1, Some(3), 2, 3, vec![Ability::Keyword(Keyword::Flying)])
    .level_band(
        4,
        None,
        4,
        4,
        vec![
            Ability::Keyword(Keyword::Flying),
            Ability::Keyword(Keyword::Vigilance),
        ],
    )
}
