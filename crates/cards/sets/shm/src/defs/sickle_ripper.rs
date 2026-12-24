use crate::ids::SICKLE_RIPPER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Sickle Ripper: Wither (This deals damage to creatures in the form of -1/-1 counters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SICKLE_RIPPER,
        "Sickle Ripper",
        "{1}{B}",
        &["Elemental", "Warrior"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Wither])
}
