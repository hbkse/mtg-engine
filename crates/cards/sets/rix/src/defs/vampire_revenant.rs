use crate::ids::VAMPIRE_REVENANT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Vampire Revenant: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VAMPIRE_REVENANT,
        "Vampire Revenant",
        "{3}{B}",
        &["Vampire", "Spirit"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Flying])
}
