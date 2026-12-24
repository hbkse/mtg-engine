use crate::ids::AIR_ELEMENTAL;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;

// Air Elemental: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AIR_ELEMENTAL,
        "Air Elemental",
        "{3}{U}{U}",
        &["Elemental"],
        4,
        4,
    )
    .with_keywords(&[Flying])
}
