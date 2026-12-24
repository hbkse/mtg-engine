use crate::ids::ROWAN_TREEFOLK;
use mtg_engine_core::card::CardDefinition;

// Rowan Treefolk: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROWAN_TREEFOLK,
        "Rowan Treefolk",
        "{3}{G}",
        &["Treefolk"],
        3,
        4,
    )
}
