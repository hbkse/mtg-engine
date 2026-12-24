use crate::ids::SEGOVIAN_ANGEL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Segovian Angel: Flying, vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(SEGOVIAN_ANGEL, "Segovian Angel", "{W}", &["Angel"], 1, 1)
        .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
}
