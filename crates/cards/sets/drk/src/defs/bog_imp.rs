use crate::ids::BOG_IMP;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;

// Bog Imp: Flying (This creature can't be blocked except by creatures with flying or reach.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(BOG_IMP, "Bog Imp", "{1}{B}", &["Imp"], 1, 1).with_keywords(&[Flying])
}
