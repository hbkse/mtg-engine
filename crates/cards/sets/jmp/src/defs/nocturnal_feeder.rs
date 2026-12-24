use crate::helpers::*;
use crate::ids::NOCTURNAL_FEEDER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Nocturnal Feeder: Flying
// When this creature dies, each opponent loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NOCTURNAL_FEEDER,
        "Nocturnal Feeder",
        "{2}{B}",
        &["Vampire", "Rogue"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_dies(drain(2))
            .with_text("When this creature dies, each opponent loses 2 life and you gain 2 life."),
    )
}
