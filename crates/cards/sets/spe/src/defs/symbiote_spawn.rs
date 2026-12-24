use crate::helpers::*;
use crate::ids::SYMBIOTE_SPAWN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Symbiote Spawn: When this creature dies, each opponent loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SYMBIOTE_SPAWN,
        "Symbiote Spawn",
        "{2}{B}",
        &["Symbiote", "Villain"],
        3,
        2,
    )
    .with_ability(
        Ability::when_dies(drain(2))
            .with_text("When this creature dies, each opponent loses 2 life and you gain 2 life."),
    )
}
