use crate::ids::PYTHON;
use mtg_engine_core::card::CardDefinition;

// Python: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(PYTHON, "Python", "{1}{B}{B}", &["Snake"], 3, 2)
}
