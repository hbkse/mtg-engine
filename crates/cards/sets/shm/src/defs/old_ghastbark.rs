use crate::ids::OLD_GHASTBARK;
use mtg_engine_core::card::CardDefinition;

// Old Ghastbark:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OLD_GHASTBARK,
        "Old Ghastbark",
        "{3}{G/W}{G/W}",
        &["Treefolk", "Warrior"],
        3,
        6,
    )
}
