use crate::ids::TORMENTED_ANGEL;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Tormented Angel: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TORMENTED_ANGEL,
        "Tormented Angel",
        "{3}{W}",
        &["Angel"],
        1,
        5,
    )
    .with_keywords(&[Keyword::Flying])
}
