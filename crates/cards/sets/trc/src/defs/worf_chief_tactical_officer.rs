use crate::ids::WORF_CHIEF_TACTICAL_OFFICER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Worf, Chief Tactical Officer: Vigilance (Attacking doesn't cause this creature to tap.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WORF_CHIEF_TACTICAL_OFFICER,
        "Worf, Chief Tactical Officer",
        "{2}{W}",
        &["Klingon", "Warrior", "Officer"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
}
