use crate::ids::SPIRE_MONITOR;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Spire Monitor: Flash
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIRE_MONITOR,
        "Spire Monitor",
        "{4}{U}",
        &["Phyrexian", "Drake"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
}
