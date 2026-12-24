use crate::ids::FAITHBEARER_PALADIN;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Faithbearer Paladin: Lifelink (Damage dealt by this creature also causes you to gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FAITHBEARER_PALADIN,
        "Faithbearer Paladin",
        "{4}{W}",
        &["Human", "Knight"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Lifelink])
}
