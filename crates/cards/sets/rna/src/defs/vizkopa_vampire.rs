use crate::ids::VIZKOPA_VAMPIRE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
// Vizkopa Vampire: Lifelink
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIZKOPA_VAMPIRE,
        "Vizkopa Vampire",
        "{2}{W/B}",
        &["Vampire"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Lifelink])
}
