use crate::ids::EXULTANT_SKYMARCHER;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Exultant Skymarcher: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EXULTANT_SKYMARCHER,
        "Exultant Skymarcher",
        "{1}{W}{W}",
        &["Vampire", "Soldier"],
        2,
        3,
    )
    .with_keywords(&[Flying])
}
