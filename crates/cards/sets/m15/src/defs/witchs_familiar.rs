use crate::ids::WITCHS_FAMILIAR;
use mtg_engine_core::card::CardDefinition;

// Witch's Familiar: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WITCHS_FAMILIAR,
        "Witch's Familiar",
        "{2}{B}",
        &["Frog"],
        2,
        3,
    )
}
