use crate::ids::KOLAGHAN_SKIRMISHER;
use mtg_engine_core::card::*;

// Kolaghan Skirmisher: Dash {2}{B} (You may cast this spell for its dash cost. If you do, it gains haste, and it's returned from the battlefield to its owner's hand at the beginning of the next end step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KOLAGHAN_SKIRMISHER,
        "Kolaghan Skirmisher",
        "{1}{B}",
        &["Human", "Warrior"],
        2,
        2,
    )
    .dash("{2}{B}")
}
