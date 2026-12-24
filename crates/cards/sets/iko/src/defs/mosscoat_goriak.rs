use crate::ids::MOSSCOAT_GORIAK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Mosscoat Goriak: Vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOSSCOAT_GORIAK,
        "Mosscoat Goriak",
        "{2}{G}",
        &["Beast"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Vigilance])
}
