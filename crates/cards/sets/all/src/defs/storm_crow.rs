use crate::ids::STORM_CROW;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Storm Crow: Flying (This creature can't be blocked except by creatures with flying or reach.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(STORM_CROW, "Storm Crow", "{1}{U}", &["Bird"], 1, 2)
        .with_keywords(&[Flying])
}
