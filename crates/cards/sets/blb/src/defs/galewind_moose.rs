use crate::ids::GALEWIND_MOOSE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Galewind Moose: Flash
// Reach, vigilance, trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GALEWIND_MOOSE,
        "Galewind Moose",
        "{4}{G}{G}",
        &["Elemental", "Elk"],
        6,
        6,
    )
    .with_keywords(&[
        Keyword::Flash,
        Keyword::Reach,
        Keyword::Vigilance,
        Keyword::Trample,
    ])
}
