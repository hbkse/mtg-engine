use crate::ids::FLEETFOOT_DANCER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Fleetfoot Dancer: Trample, lifelink, haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLEETFOOT_DANCER,
        "Fleetfoot Dancer",
        "{1}{R}{G}{W}",
        &["Elf", "Druid"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Trample, Keyword::Lifelink, Keyword::Haste])
}
