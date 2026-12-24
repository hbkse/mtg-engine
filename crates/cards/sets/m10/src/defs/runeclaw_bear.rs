use crate::ids::RUNECLAW_BEAR;
use mtg_engine_core::card::CardDefinition;

// Runeclaw Bear: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(RUNECLAW_BEAR, "Runeclaw Bear", "{1}{G}", &["Bear"], 2, 2)
}
