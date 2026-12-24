use crate::ids::MURMURING_PHANTASM;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Murmuring Phantasm: Defender
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MURMURING_PHANTASM,
        "Murmuring Phantasm",
        "{1}{U}",
        &["Spirit"],
        0,
        5,
    )
    .with_keywords(&[Keyword::Defender])
}
