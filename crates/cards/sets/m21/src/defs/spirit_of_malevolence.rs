use crate::helpers::*;
use crate::ids::SPIRIT_OF_MALEVOLENCE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Spirit of Malevolence: When this creature dies, each opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIRIT_OF_MALEVOLENCE,
        "Spirit of Malevolence",
        "{1}{B}",
        &["Spirit"],
        2,
        1,
    )
    .with_ability(
        Ability::when_dies(drain(1))
            .with_text("When this creature dies, each opponent loses 1 life and you gain 1 life."),
    )
}
