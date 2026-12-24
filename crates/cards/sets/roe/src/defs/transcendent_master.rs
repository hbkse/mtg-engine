use crate::ids::TRANSCENDENT_MASTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Transcendent Master: Level up {1} ({1}: Put a level counter on this. Level up only as a sorcery.)
// LEVEL 6-11
// 6/6
// Lifelink
// LEVEL 12+
// 9/9
// Lifelink, indestructible
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRANSCENDENT_MASTER,
        "Transcendent Master",
        "{1}{W}{W}",
        &["Human", "Cleric", "Avatar"],
        3,
        3,
    )
    .with_ability(Ability::level_up("{1}"))
    .level_band(6, Some(11), 6, 6, vec![Ability::Keyword(Keyword::Lifelink)])
    .level_band(
        12,
        None,
        9,
        9,
        vec![
            Ability::Keyword(Keyword::Lifelink),
            Ability::Keyword(Keyword::Indestructible),
        ],
    )
}
