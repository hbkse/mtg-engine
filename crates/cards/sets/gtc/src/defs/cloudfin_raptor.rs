use crate::ids::CLOUDFIN_RAPTOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Cloudfin Raptor: Flying
// Evolve
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLOUDFIN_RAPTOR,
        "Cloudfin Raptor",
        "{U}",
        &["Bird", "Mutant"],
        0,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::evolve())
}
