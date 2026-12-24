use crate::ids::YOKED_OX;
use mtg_engine_core::card::CardDefinition;

// Yoked Ox: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(YOKED_OX, "Yoked Ox", "{W}", &["Ox"], 0, 4)
}
