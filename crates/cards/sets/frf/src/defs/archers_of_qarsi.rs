use crate::ids::ARCHERS_OF_QARSI;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Archers of Qarsi: Defender
// Reach (This creature can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCHERS_OF_QARSI,
        "Archers of Qarsi",
        "{3}{G}",
        &["Snake", "Archer"],
        5,
        2,
    )
    .with_keywords(&[Keyword::Defender, Keyword::Reach])
}
