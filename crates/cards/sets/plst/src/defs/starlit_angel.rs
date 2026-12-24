use crate::ids::STARLIT_ANGEL;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Starlit Angel: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STARLIT_ANGEL,
        "Starlit Angel",
        "{3}{W}{W}",
        &["Angel"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Flying])
}
