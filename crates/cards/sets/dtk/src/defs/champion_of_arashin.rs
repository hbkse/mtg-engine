use crate::ids::CHAMPION_OF_ARASHIN;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Champion of Arashin: Lifelink (Damage dealt by this creature also causes you to gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHAMPION_OF_ARASHIN,
        "Champion of Arashin",
        "{3}{W}",
        &["Dog", "Warrior"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Lifelink])
}
