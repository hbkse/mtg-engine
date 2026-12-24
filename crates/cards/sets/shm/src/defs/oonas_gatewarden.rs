use crate::ids::OONAS_GATEWARDEN;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Oona's Gatewarden: Defender, flying
// Wither (This deals damage to creatures in the form of -1/-1 counters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OONAS_GATEWARDEN,
        "Oona's Gatewarden",
        "{U/B}",
        &["Faerie", "Soldier"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Defender, Keyword::Flying, Keyword::Wither])
}
