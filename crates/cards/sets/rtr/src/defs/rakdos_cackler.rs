use crate::ids::RAKDOS_CACKLER;
use mtg_engine_core::card::CardDefinition;

// Rakdos Cackler: Unleash
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAKDOS_CACKLER, "Rakdos Cackler", "{B/R}", &["Devil"], 1, 1).unleash()
}
