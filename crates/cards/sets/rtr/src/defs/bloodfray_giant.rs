use crate::ids::BLOODFRAY_GIANT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Bloodfray Giant: Trample
// Unleash
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODFRAY_GIANT,
        "Bloodfray Giant",
        "{2}{R}{R}",
        &["Giant"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Trample])
    .unleash()
}
