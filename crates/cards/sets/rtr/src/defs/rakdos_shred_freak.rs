use crate::ids::RAKDOS_SHRED_FREAK;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Rakdos Shred-Freak: Haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAKDOS_SHRED_FREAK,
        "Rakdos Shred-Freak",
        "{B/R}{B/R}",
        &["Human", "Berserker"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Haste])
}
