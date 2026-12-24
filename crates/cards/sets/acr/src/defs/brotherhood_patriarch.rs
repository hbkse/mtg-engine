use crate::helpers::*;
use crate::ids::BROTHERHOOD_PATRIARCH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Brotherhood Patriarch: When this creature dies, each opponent loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BROTHERHOOD_PATRIARCH,
        "Brotherhood Patriarch",
        "{3}{B}",
        &["Human", "Assassin"],
        4,
        1,
    )
    .with_ability(
        Ability::when_dies(drain(2))
            .with_text("When this creature dies, each opponent loses 2 life and you gain 2 life."),
    )
}
