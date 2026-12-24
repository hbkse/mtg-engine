use crate::ids::GREAT_HART;
use mtg_engine_core::card::CardDefinition;

// Great Hart:
pub fn card() -> CardDefinition {
    CardDefinition::creature(GREAT_HART, "Great Hart", "{3}{W}", &["Elk"], 2, 4)
}
