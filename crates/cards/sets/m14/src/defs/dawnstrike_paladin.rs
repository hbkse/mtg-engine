use crate::ids::DAWNSTRIKE_PALADIN;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Dawnstrike Paladin: Vigilance
// Lifelink
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAWNSTRIKE_PALADIN,
        "Dawnstrike Paladin",
        "{3}{W}{W}",
        &["Human", "Knight"],
        2,
        4,
    )
    .with_keywords(&[Vigilance, Lifelink])
}
