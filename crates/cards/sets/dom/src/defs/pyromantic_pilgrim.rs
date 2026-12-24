use crate::ids::PYROMANTIC_PILGRIM;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::card::CardDefinition;

// Pyromantic Pilgrim: Haste (This creature can attack and {T} as soon as it comes under your control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PYROMANTIC_PILGRIM,
        "Pyromantic Pilgrim",
        "{2}{R}",
        &["Human", "Wizard"],
        3,
        1,
    )
    .with_keywords(&[Haste])
}
