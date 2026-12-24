use crate::ids::GORE_SWINE;
use mtg_engine_core::card::*;

// Gore Swine:
pub fn card() -> CardDefinition {
    CardDefinition::creature(GORE_SWINE, "Gore Swine", "{2}{R}", &["Boar"], 4, 1)
}
