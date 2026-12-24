use crate::ids::BOROS_SWIFTBLADE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Boros Swiftblade: Double strike (This creature deals both first-strike and regular combat damage.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOROS_SWIFTBLADE,
        "Boros Swiftblade",
        "{R}{W}",
        &["Human", "Soldier"],
        1,
        2,
    )
    .with_keywords(&[Keyword::DoubleStrike])
}
