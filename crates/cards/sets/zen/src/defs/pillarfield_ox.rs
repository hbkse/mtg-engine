use crate::ids::PILLARFIELD_OX;
use mtg_engine_core::card::CardDefinition;

// Pillarfield Ox: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(PILLARFIELD_OX, "Pillarfield Ox", "{3}{W}", &["Ox"], 2, 4)
}
