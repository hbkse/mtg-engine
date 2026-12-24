use crate::ids::BISHOPS_SOLDIER;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Bishop's Soldier: Lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BISHOPS_SOLDIER,
        "Bishop's Soldier",
        "{1}{W}",
        &["Vampire", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Lifelink])
}
