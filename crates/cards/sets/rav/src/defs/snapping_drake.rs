use crate::ids::SNAPPING_DRAKE;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Snapping Drake: Flying (This creature can't be blocked except by creatures with flying or reach.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SNAPPING_DRAKE, "Snapping Drake", "{3}{U}", &["Drake"], 3, 2)
        .with_keywords(&[Flying])
}
