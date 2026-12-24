use crate::ids::TANGLE_MANTIS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Tangle Mantis: Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TANGLE_MANTIS,
        "Tangle Mantis",
        "{2}{G}{G}",
        &["Insect"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Trample])
}
