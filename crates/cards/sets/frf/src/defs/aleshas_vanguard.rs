use crate::ids::ALESHAS_VANGUARD;
use mtg_engine_core::card::*;

// Alesha's Vanguard: Dash {2}{B} (You may cast this spell for its dash cost. If you do, it gains haste, and it's returned from the battlefield to its owner's hand at the beginning of the next end step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALESHAS_VANGUARD,
        "Alesha's Vanguard",
        "{3}{B}",
        &["Orc", "Warrior"],
        3,
        3,
    )
    .dash("{2}{B}")
}
