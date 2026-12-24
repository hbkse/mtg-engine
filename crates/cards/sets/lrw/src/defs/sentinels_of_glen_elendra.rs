use crate::ids::SENTINELS_OF_GLEN_ELENDRA;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Sentinels of Glen Elendra: Flash
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SENTINELS_OF_GLEN_ELENDRA,
        "Sentinels of Glen Elendra",
        "{3}{U}",
        &["Faerie", "Soldier"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
}
