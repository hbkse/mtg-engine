use crate::ids::STORMRIDER_SPIRIT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Stormrider Spirit: Flash
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORMRIDER_SPIRIT,
        "Stormrider Spirit",
        "{4}{U}",
        &["Spirit"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
}
