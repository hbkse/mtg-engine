use crate::ids::IRONROOT_TREEFOLK;
use mtg_engine_core::card::CardDefinition;

// Ironroot Treefolk: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IRONROOT_TREEFOLK,
        "Ironroot Treefolk",
        "{4}{G}",
        &["Treefolk"],
        3,
        5,
    )
}
