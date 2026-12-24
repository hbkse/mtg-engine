use crate::ids::CANOPY_GORGER;
use mtg_engine_core::card::CardDefinition;

// Canopy Gorger: vanilla 6/5.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CANOPY_GORGER, "Canopy Gorger", "{4}{G}{G}", &["Wurm"], 6, 5)
}
