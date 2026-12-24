use crate::ids::UPDRAFT_ELEMENTAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Updraft Elemental: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UPDRAFT_ELEMENTAL,
        "Updraft Elemental",
        "{2}{U}",
        &["Elemental"],
        1,
        4,
    )
    .with_keywords(&[Keyword::Flying])
}
