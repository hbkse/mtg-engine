use crate::ids::GAEAS_SKYFOLK;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Gaea's Skyfolk: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GAEAS_SKYFOLK,
        "Gaea's Skyfolk",
        "{G}{U}",
        &["Elf", "Merfolk"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
}
