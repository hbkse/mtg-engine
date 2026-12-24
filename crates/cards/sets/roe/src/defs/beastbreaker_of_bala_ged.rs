use crate::ids::BEASTBREAKER_OF_BALA_GED;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Beastbreaker of Bala Ged: Level up {2}{G} ({2}{G}: Put a level counter on this. Level up only as a sorcery.)
// LEVEL 1-3
// 4/4
// LEVEL 4+
// 6/6
// Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BEASTBREAKER_OF_BALA_GED,
        "Beastbreaker of Bala Ged",
        "{1}{G}",
        &["Human", "Warrior"],
        2,
        2,
    )
    .with_ability(Ability::level_up("{2}{G}"))
    .level_band(1, Some(3), 4, 4, vec![])
    .level_band(4, None, 6, 6, vec![Ability::Keyword(Keyword::Trample)])
}
