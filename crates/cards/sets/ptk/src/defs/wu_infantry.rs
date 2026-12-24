use crate::ids::WU_INFANTRY;
use mtg_engine_core::card::CardDefinition;

// Wu Infantry: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WU_INFANTRY,
        "Wu Infantry",
        "{1}{U}",
        &["Human", "Soldier"],
        2,
        1,
    )
}
