use crate::ids::BLANCHWOOD_TREEFOLK;
use mtg_engine_core::card::CardDefinition;

// Blanchwood Treefolk:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLANCHWOOD_TREEFOLK,
        "Blanchwood Treefolk",
        "{4}{G}",
        &["Treefolk"],
        4,
        5,
    )
}
