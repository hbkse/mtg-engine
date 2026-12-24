use crate::ids::LIVING_TEMPEST;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Living Tempest: Flash
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIVING_TEMPEST,
        "Living Tempest",
        "{4}{U}",
        &["Elemental"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
}
