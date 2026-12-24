use crate::ids::CORNERED_CROOK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cornered Crook: When this creature enters, you may sacrifice an artifact. When you do, this creature deals 3 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CORNERED_CROOK,
        "Cornered Crook",
        "{4}{R}",
        &["Lizard", "Warrior"],
        5,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Sacrifice {
                filter: ObjectFilter::permanent().with_type(Artifact),
            },
            // Rule 603.12: the reflexive trigger chooses its target when it goes on the stack.
            then: Some(Box::new(Effect::ReflexiveTrigger {
                targets: vec![TargetSpec::any_target()],
                effect: Box::new(Effect::damage(3, 0)),
            })),
            otherwise: None,
        })
        .with_text("When this creature enters, you may sacrifice an artifact. When you do, this creature deals 3 damage to any target."),
    )
}
