use crate::ids::KNIGHT_OF_MEADOWGRAIN;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Knight of Meadowgrain: First strike
// Lifelink (Damage dealt by this creature also causes you to gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KNIGHT_OF_MEADOWGRAIN,
        "Knight of Meadowgrain",
        "{W}{W}",
        &["Kithkin", "Knight"],
        2,
        2,
    )
    .with_keywords(&[Keyword::FirstStrike, Keyword::Lifelink])
}
