use crate::ids::HAWKEYE_CLINT_BARTON;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Hawkeye, Clint Barton: Vigilance (Attacking doesn't cause this creature to tap.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAWKEYE_CLINT_BARTON,
        "Hawkeye, Clint Barton",
        "{3}{W}",
        &["Human", "Archer", "Hero"],
        3,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
}
