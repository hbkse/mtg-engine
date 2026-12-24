use crate::ids::WIND_STRIDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Wind Strider: Flash (You may cast this spell any time you could cast an instant.)
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WIND_STRIDER,
        "Wind Strider",
        "{4}{U}",
        &["Merfolk", "Wizard"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
}
