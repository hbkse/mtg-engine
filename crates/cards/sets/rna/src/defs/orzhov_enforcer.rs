use crate::ids::ORZHOV_ENFORCER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Orzhov Enforcer: Deathtouch
// Afterlife 1 (When this creature dies, create a 1/1 white and black Spirit creature token with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORZHOV_ENFORCER,
        "Orzhov Enforcer",
        "{1}{B}",
        &["Human", "Rogue"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(Ability::afterlife(1))
}
