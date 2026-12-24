use crate::ids::VERNADI_SHIELDMATE;
use mtg_engine_core::ability::Keyword::Vigilance;
use mtg_engine_core::card::CardDefinition;

// Vernadi Shieldmate: Vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VERNADI_SHIELDMATE,
        "Vernadi Shieldmate",
        "{1}{G/W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Vigilance])
}
