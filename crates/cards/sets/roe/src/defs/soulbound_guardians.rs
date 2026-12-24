use crate::ids::SOULBOUND_GUARDIANS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Soulbound Guardians: Defender, flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOULBOUND_GUARDIANS,
        "Soulbound Guardians",
        "{4}{W}",
        &["Kor", "Spirit"],
        4,
        5,
    )
    .with_keywords(&[Keyword::Defender, Keyword::Flying])
}
