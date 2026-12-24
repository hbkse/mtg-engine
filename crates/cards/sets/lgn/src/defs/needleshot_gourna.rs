use crate::ids::NEEDLESHOT_GOURNA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Needleshot Gourna: Reach (This creature can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEEDLESHOT_GOURNA,
        "Needleshot Gourna",
        "{4}{G}{G}",
        &["Beast"],
        3,
        6,
    )
    .with_keywords(&[Keyword::Reach])
}
