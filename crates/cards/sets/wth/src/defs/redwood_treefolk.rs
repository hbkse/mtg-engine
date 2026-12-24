use crate::ids::REDWOOD_TREEFOLK;
use mtg_engine_core::card::CardDefinition;

// Redwood Treefolk: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REDWOOD_TREEFOLK,
        "Redwood Treefolk",
        "{4}{G}",
        &["Treefolk"],
        3,
        6,
    )
}
