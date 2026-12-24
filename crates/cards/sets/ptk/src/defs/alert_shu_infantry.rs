use crate::ids::ALERT_SHU_INFANTRY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Alert Shu Infantry: Vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALERT_SHU_INFANTRY,
        "Alert Shu Infantry",
        "{2}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Vigilance])
}
