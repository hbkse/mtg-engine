use crate::ids::GIFTED_AETHERBORN;
use mtg_engine_core::ability::Keyword::{Deathtouch, Lifelink};
use mtg_engine_core::card::CardDefinition;

// Gifted Aetherborn: Deathtouch, lifelink
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GIFTED_AETHERBORN,
        "Gifted Aetherborn",
        "{B}{B}",
        &["Aetherborn", "Vampire"],
        2,
        3,
    )
    .with_keywords(&[Deathtouch, Lifelink])
}
