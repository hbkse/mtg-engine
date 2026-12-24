use crate::ids::MARISIS_TWINCLAWS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Marisi's Twinclaws: Double strike
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARISIS_TWINCLAWS,
        "Marisi's Twinclaws",
        "{2}{R/W}{G}",
        &["Cat", "Warrior"],
        2,
        4,
    )
    .with_keywords(&[Keyword::DoubleStrike])
}
