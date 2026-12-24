use crate::ids::MINISTRANT_OF_OBLIGATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Ministrant of Obligation: Afterlife 2 (When this creature dies, create two 1/1 white and black Spirit creature tokens with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MINISTRANT_OF_OBLIGATION,
        "Ministrant of Obligation",
        "{2}{W}",
        &["Human", "Cleric"],
        2,
        1,
    )
    .with_ability(Ability::afterlife(2))
}
