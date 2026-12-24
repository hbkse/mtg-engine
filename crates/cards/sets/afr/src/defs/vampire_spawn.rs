use crate::helpers::*;
use crate::ids::VAMPIRE_SPAWN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Vampire Spawn: When this creature enters, each opponent loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VAMPIRE_SPAWN, "Vampire Spawn", "{2}{B}", &["Vampire"], 2, 3)
        .with_ability(Ability::when_enters(drain_that_much(2)).with_text(
            "When this creature enters, each opponent loses 2 life and you gain 2 life.",
        ))
}
