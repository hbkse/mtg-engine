use crate::ids::SOKKA_WOLF_COVES_PROTECTOR;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Sokka, Wolf Cove's Protector: Vigilance (Attacking doesn't cause this creature to tap.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOKKA_WOLF_COVES_PROTECTOR,
        "Sokka, Wolf Cove's Protector",
        "{2}{W}",
        &["Human", "Warrior", "Ally"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
}
