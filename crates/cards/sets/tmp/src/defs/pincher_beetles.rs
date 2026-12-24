use crate::ids::PINCHER_BEETLES;
use mtg_engine_core::ability::Keyword::Shroud;
use mtg_engine_core::card::CardDefinition;

// Pincher Beetles: Shroud (This creature can't be the target of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PINCHER_BEETLES,
        "Pincher Beetles",
        "{2}{G}",
        &["Insect"],
        3,
        1,
    )
    .with_keywords(&[Shroud])
}
