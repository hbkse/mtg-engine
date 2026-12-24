use crate::ids::AFFA_PROTECTOR;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Affa Protector: Vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AFFA_PROTECTOR,
        "Affa Protector",
        "{2}{W}",
        &["Human", "Soldier", "Ally"],
        1,
        4,
    )
    .with_keywords(&[Keyword::Vigilance])
}
