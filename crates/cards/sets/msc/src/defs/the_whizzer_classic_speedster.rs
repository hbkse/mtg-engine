use crate::ids::THE_WHIZZER_CLASSIC_SPEEDSTER;
use mtg_engine_core::ability::Keyword::{FirstStrike, Haste};
use mtg_engine_core::card::CardDefinition;

// The Whizzer, Classic Speedster: First strike, haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_WHIZZER_CLASSIC_SPEEDSTER,
        "The Whizzer, Classic Speedster",
        "{3}{R}",
        &["Human", "Hero"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[FirstStrike, Haste])
}
