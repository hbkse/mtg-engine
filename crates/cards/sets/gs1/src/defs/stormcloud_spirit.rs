use crate::ids::STORMCLOUD_SPIRIT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Stormcloud Spirit: Flying (This creature can't be blocked except by creatures with flying or reach.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORMCLOUD_SPIRIT,
        "Stormcloud Spirit",
        "{3}{U}{U}",
        &["Spirit"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
}
