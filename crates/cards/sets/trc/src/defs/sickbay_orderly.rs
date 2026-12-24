use crate::ids::SICKBAY_ORDERLY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Sickbay Orderly: Lifelink (Damage dealt by this creature also causes you to gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SICKBAY_ORDERLY,
        "Sickbay Orderly",
        "{2}{W}",
        &["Caitian", "Doctor"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Lifelink])
}
