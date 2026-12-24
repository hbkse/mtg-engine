use crate::ids::CRASH_OF_RHINOS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Crash of Rhinos: Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRASH_OF_RHINOS,
        "Crash of Rhinos",
        "{6}{G}{G}",
        &["Rhino"],
        8,
        4,
    )
    .with_keywords(&[Keyword::Trample])
}
