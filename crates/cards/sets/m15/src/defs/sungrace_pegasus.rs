use crate::ids::SUNGRACE_PEGASUS;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Sungrace Pegasus: Flying
// Lifelink (Damage dealt by this creature also causes you to gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUNGRACE_PEGASUS,
        "Sungrace Pegasus",
        "{1}{W}",
        &["Pegasus"],
        1,
        2,
    )
    .with_keywords(&[Flying, Lifelink])
}
