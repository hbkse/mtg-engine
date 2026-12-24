use crate::ids::MOORISH_CAVALRY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Moorish Cavalry: Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOORISH_CAVALRY,
        "Moorish Cavalry",
        "{2}{W}{W}",
        &["Human", "Knight"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Trample])
}
