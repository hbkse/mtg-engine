use crate::ids::TAJURU_BLIGHTBLADE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Tajuru Blightblade: Deathtouch
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TAJURU_BLIGHTBLADE,
        "Tajuru Blightblade",
        "{G}",
        &["Elf", "Rogue"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Deathtouch])
}
