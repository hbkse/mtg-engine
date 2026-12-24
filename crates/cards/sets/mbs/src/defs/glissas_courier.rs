use crate::ids::GLISSAS_COURIER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Glissa's Courier: Mountainwalk (This creature can't be blocked as long as defending player controls a Mountain.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLISSAS_COURIER,
        "Glissa's Courier",
        "{1}{G}{G}",
        &["Phyrexian", "Horror"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Mountainwalk])
}
