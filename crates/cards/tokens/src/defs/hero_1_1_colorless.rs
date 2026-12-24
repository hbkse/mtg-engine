use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;

/// "A 1/1 colorless Hero creature token" (the token job select creates,
/// rule 702.182a).
pub fn token() -> CardDefinition {
    creature("Hero", &[], &["Hero"], 1, 1)
}
