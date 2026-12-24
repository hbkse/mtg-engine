use crate::ids::IMPERIOUS_OLIGARCH;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance};
use mtg_engine_core::card::CardDefinition;

// Imperious Oligarch: Vigilance
// Afterlife 1 (When this creature dies, create a 1/1 white and black Spirit creature token with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IMPERIOUS_OLIGARCH,
        "Imperious Oligarch",
        "{W}{B}",
        &["Human", "Cleric"],
        2,
        1,
    )
    .with_keywords(&[Vigilance])
    .with_ability(Ability::afterlife(1))
}
