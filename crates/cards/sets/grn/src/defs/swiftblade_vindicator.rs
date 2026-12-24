use crate::ids::SWIFTBLADE_VINDICATOR;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Swiftblade Vindicator: Double strike, vigilance, trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SWIFTBLADE_VINDICATOR,
        "Swiftblade Vindicator",
        "{R}{W}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_keywords(&[DoubleStrike, Vigilance, Trample])
}
