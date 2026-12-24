use crate::ids::THRABEN_VALIANT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Thraben Valiant: Vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THRABEN_VALIANT,
        "Thraben Valiant",
        "{1}{W}",
        &["Human", "Soldier"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Vigilance])
}
