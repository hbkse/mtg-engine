use crate::ids::VODALIAN_SOLDIERS;
use mtg_engine_core::card::CardDefinition;

// Vodalian Soldiers: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VODALIAN_SOLDIERS,
        "Vodalian Soldiers",
        "{1}{U}",
        &["Merfolk", "Soldier"],
        1,
        2,
    )
}
