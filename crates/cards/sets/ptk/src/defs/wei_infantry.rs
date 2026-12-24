use crate::ids::WEI_INFANTRY;
use mtg_engine_core::card::CardDefinition;

// Wei Infantry: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WEI_INFANTRY,
        "Wei Infantry",
        "{1}{B}",
        &["Human", "Soldier"],
        2,
        1,
    )
}
