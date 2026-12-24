use crate::ids::SCIENTIST_SUPREME_OF_A_I_M;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Scientist Supreme of A.I.M.: Pay 2 life: Copy target activated or triggered ability you control from an artifact source. You may choose new targets for the copy. Activate only during your turn and only once each turn. (Mana abilities can't be targeted.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCIENTIST_SUPREME_OF_A_I_M,
        "Scientist Supreme of A.I.M.",
        "{U}{B}",
        &["Human", "Scientist", "Villain"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        // Rule 707.10: the copy's controller may choose new targets.
        Ability::Activated(ActivatedAbility {
            once_per_turn: true,
            condition: Some(Condition::YourTurn),
            ..ActivatedAbility::new(
                vec![Cost::PayLife(2)],
                vec![TargetSpec::with_filter(TargetFilter::stack_ability(ControllerFilter::You).from_source(ObjectFilter::permanent().with_type(CardType::Artifact)))],
                Effect::CopyAbility { target: Objects::Target(0) },
            )
        })
        .with_text("Pay 2 life: Copy target activated or triggered ability you control from an artifact source. You may choose new targets for the copy. Activate only during your turn and only once each turn."),
    )
}
