use crate::ids::WINDSEEKER_CENTAUR;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Windseeker Centaur: Vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WINDSEEKER_CENTAUR,
        "Windseeker Centaur",
        "{1}{R}{R}",
        &["Centaur"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Vigilance])
}
