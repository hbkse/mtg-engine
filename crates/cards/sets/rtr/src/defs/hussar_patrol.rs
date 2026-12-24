use crate::ids::HUSSAR_PATROL;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Hussar Patrol: Flash
// Vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HUSSAR_PATROL,
        "Hussar Patrol",
        "{2}{W}{U}",
        &["Human", "Knight"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Vigilance])
}
