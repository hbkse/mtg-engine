use crate::ids::KITHKIN_BILLYRIDER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Kithkin Billyrider: Double strike
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KITHKIN_BILLYRIDER,
        "Kithkin Billyrider",
        "{2}{W}",
        &["Kithkin", "Knight"],
        1,
        3,
    )
    .with_keywords(&[Keyword::DoubleStrike])
}
