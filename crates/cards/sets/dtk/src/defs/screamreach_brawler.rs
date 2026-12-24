use crate::ids::SCREAMREACH_BRAWLER;
use mtg_engine_core::card::*;

// Screamreach Brawler: Dash {1}{R} (You may cast this spell for its dash cost. If you do, it gains haste, and it's returned from the battlefield to its owner's hand at the beginning of the next end step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCREAMREACH_BRAWLER,
        "Screamreach Brawler",
        "{2}{R}",
        &["Orc", "Berserker"],
        2,
        3,
    )
    .dash("{1}{R}")
}
