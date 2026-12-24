use crate::ids::SNARE_THOPTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Snare Thopter: Flying, haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(SNARE_THOPTER, "Snare Thopter", "{4}", &["Thopter"], 3, 2)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flying, Keyword::Haste])
}
