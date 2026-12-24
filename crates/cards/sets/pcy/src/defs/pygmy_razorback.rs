use crate::ids::PYGMY_RAZORBACK;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Pygmy Razorback: Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PYGMY_RAZORBACK,
        "Pygmy Razorback",
        "{1}{G}",
        &["Boar"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Trample])
}
