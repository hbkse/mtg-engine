use crate::ids::SOLTARI_FOOT_SOLDIER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Soltari Foot Soldier: Shadow (This creature can block or be blocked by only creatures with shadow.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOLTARI_FOOT_SOLDIER,
        "Soltari Foot Soldier",
        "{W}",
        &["Soltari", "Soldier"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Shadow])
}
