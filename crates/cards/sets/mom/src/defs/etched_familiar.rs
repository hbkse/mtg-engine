use crate::helpers::*;
use crate::ids::ETCHED_FAMILIAR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};

// Etched Familiar: When this creature dies, each opponent loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ETCHED_FAMILIAR,
        "Etched Familiar",
        "{2}{B}",
        &["Phyrexian", "Fox"],
        3,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::when_dies(drain(2))
            .with_text("When this creature dies, each opponent loses 2 life and you gain 2 life."),
    )
}
