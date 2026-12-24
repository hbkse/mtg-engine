use crate::ids::BRUSHSTRIDER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::*;

// Brushstrider: Vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(BRUSHSTRIDER, "Brushstrider", "{1}{G}", &["Beast"], 3, 1)
        .with_keywords(&[Keyword::Vigilance])
}
