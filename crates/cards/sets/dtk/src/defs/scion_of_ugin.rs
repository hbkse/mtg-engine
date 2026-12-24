use crate::ids::SCION_OF_UGIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Scion of Ugin: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCION_OF_UGIN,
        "Scion of Ugin",
        "{6}",
        &["Dragon", "Spirit"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
}
