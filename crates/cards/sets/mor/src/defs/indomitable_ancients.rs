use crate::ids::INDOMITABLE_ANCIENTS;
use mtg_engine_core::card::CardDefinition;

// Indomitable Ancients:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INDOMITABLE_ANCIENTS,
        "Indomitable Ancients",
        "{2}{W}{W}",
        &["Treefolk", "Warrior"],
        2,
        10,
    )
}
