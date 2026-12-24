use crate::ids::REGAL_UNICORN;
use mtg_engine_core::card::CardDefinition;

// Regal Unicorn: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(REGAL_UNICORN, "Regal Unicorn", "{2}{W}", &["Unicorn"], 2, 3)
}
