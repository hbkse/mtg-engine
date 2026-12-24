use crate::helpers::*;
use crate::ids::WILDVINE_PUMMELER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Wildvine Pummeler: Vivid — This spell costs {1} less to cast for each color among permanents you control.
// Reach, trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WILDVINE_PUMMELER,
        "Wildvine Pummeler",
        "{6}{G}",
        &["Giant", "Berserker"],
        6,
        5,
    )
    .with_ability(Ability::CostsLessBy(vivid()))
    .with_keywords(&[Keyword::Reach, Keyword::Trample])
}
