use crate::ids::RHOX_WAR_MONK;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Rhox War Monk: Lifelink
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RHOX_WAR_MONK,
        "Rhox War Monk",
        "{G}{W}{U}",
        &["Rhino", "Monk"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Lifelink])
}
