use crate::ids::VETERAN_CAVALIER;
use mtg_engine_core::ability::Keyword::Vigilance;
use mtg_engine_core::card::CardDefinition;

// Veteran Cavalier: Vigilance (Attacking doesn't cause this creature to tap.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VETERAN_CAVALIER,
        "Veteran Cavalier",
        "{W}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_keywords(&[Vigilance])
}
