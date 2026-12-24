use crate::ids::SUMMIT_PROWLER;
use mtg_engine_core::card::*;

// Summit Prowler:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUMMIT_PROWLER,
        "Summit Prowler",
        "{2}{R}{R}",
        &["Yeti"],
        4,
        3,
    )
}
