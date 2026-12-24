use crate::ids::BOROS_RECRUIT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Boros Recruit: ({R/W} can be paid with either {R} or {W}.)
// First strike
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOROS_RECRUIT,
        "Boros Recruit",
        "{R/W}",
        &["Goblin", "Soldier"],
        1,
        1,
    )
    .with_keywords(&[Keyword::FirstStrike])
}
