use crate::ids::VASSAL_SOUL;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Vassal Soul: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VASSAL_SOUL,
        "Vassal Soul",
        "{1}{W/U}{W/U}",
        &["Spirit"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
}
