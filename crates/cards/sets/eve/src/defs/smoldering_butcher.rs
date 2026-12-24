use crate::ids::SMOLDERING_BUTCHER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Smoldering Butcher: Wither (This deals damage to creatures in the form of -1/-1 counters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SMOLDERING_BUTCHER,
        "Smoldering Butcher",
        "{3}{B}",
        &["Elemental", "Warrior"],
        4,
        2,
    )
    .with_keywords(&[Keyword::Wither])
}
