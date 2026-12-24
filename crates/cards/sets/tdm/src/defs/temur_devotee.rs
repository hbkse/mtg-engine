use crate::helpers::*;
use crate::ids::TEMUR_DEVOTEE;
use mtg_engine_core::ability::Keyword::Defender;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Blue, Green, Red};

// Temur Devotee: Defender
// {1}: Add {G}, {U}, or {R}. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEMUR_DEVOTEE,
        "Temur Devotee",
        "{1}{U}",
        &["Human", "Druid"],
        3,
        3,
    )
    .with_keywords(&[Defender])
    .with_ability(devotee_mana([Green, Blue, Red]))
}
