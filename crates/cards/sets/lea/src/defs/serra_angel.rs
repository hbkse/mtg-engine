use crate::ids::SERRA_ANGEL;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Serra Angel: Flying, vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SERRA_ANGEL, "Serra Angel", "{3}{W}{W}", &["Angel"], 4, 4)
        .with_keywords(&[Flying, Vigilance])
}
