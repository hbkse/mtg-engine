use crate::ids::SEAGRAF_SKAAB;
use mtg_engine_core::card::CardDefinition;

// Seagraf Skaab:
pub fn card() -> CardDefinition {
    CardDefinition::creature(SEAGRAF_SKAAB, "Seagraf Skaab", "{1}{U}", &["Zombie"], 1, 3)
}
