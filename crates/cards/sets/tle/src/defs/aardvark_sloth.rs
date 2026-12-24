use crate::ids::AARDVARK_SLOTH;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Aardvark Sloth: Lifelink (Damage dealt by this creature also causes you to gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AARDVARK_SLOTH,
        "Aardvark Sloth",
        "{3}{W}",
        &["Sloth", "Beast"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Lifelink])
}
