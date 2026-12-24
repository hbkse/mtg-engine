use crate::ids::CABAL_EVANGEL;
use mtg_engine_core::card::CardDefinition;

// Cabal Evangel:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CABAL_EVANGEL,
        "Cabal Evangel",
        "{1}{B}",
        &["Human", "Cleric"],
        2,
        2,
    )
}
