use crate::helpers::*;
use crate::ids::PACTDOLL_TERROR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Pactdoll Terror: Whenever this creature or another artifact you control enters, each opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PACTDOLL_TERROR,
        "Pactdoll Terror",
        "{3}{B}",
        &["Toy"],
        3,
        4,
    )
    .also_type(CardType::Artifact)
    // This creature is itself an artifact you control, so one filter covers
    // "this creature or another artifact".
    .with_ability(
        Ability::triggered(
            Trigger::enters(this_or(ObjectFilter::permanent().with_type(CardType::Artifact).you_control())),
            vec![],
            drain(1),
        )
        .with_text("Whenever this creature or another artifact you control enters, each opponent loses 1 life and you gain 1 life."),
    )
}
