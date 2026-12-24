use crate::ids::GRIFFIN_SENTINEL;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Griffin Sentinel: Flying
// Vigilance (Attacking doesn't cause this creature to tap.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRIFFIN_SENTINEL,
        "Griffin Sentinel",
        "{2}{W}",
        &["Griffin"],
        1,
        3,
    )
    .with_keywords(&[Flying, Vigilance])
}
