use crate::ids::UNDERDARK_BASILISK;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Underdark Basilisk: Deathtouch
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNDERDARK_BASILISK,
        "Underdark Basilisk",
        "{1}{G}",
        &["Basilisk"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Deathtouch])
}
