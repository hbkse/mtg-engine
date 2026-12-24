use crate::helpers::*;
use crate::ids::SANGUINE_SYPHONER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Sanguine Syphoner: Whenever this creature attacks, each opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SANGUINE_SYPHONER,
        "Sanguine Syphoner",
        "{1}{B}",
        &["Vampire", "Warlock"],
        1,
        3,
    )
    .with_ability(Ability::when_attacks(drain_that_much(1)).with_text(
        "Whenever this creature attacks, each opponent loses 1 life and you gain 1 life.",
    ))
}
