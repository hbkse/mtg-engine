use crate::ids::MARDU_SCOUT;
use mtg_engine_core::card::*;

// Mardu Scout: Dash {1}{R} (You may cast this spell for its dash cost. If you do, it gains haste, and it's returned from the battlefield to its owner's hand at the beginning of the next end step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARDU_SCOUT,
        "Mardu Scout",
        "{R}{R}",
        &["Goblin", "Scout"],
        3,
        1,
    )
    .dash("{1}{R}")
}
