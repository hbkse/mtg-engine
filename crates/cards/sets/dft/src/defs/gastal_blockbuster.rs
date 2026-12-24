use crate::helpers::*;
use crate::ids::GASTAL_BLOCKBUSTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Gastal Blockbuster: When this creature enters, you may sacrifice a creature or Vehicle. When you do, destroy target artifact an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GASTAL_BLOCKBUSTER,
        "Gastal Blockbuster",
        "{2}{R}",
        &["Human", "Berserker"],
        3,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Sacrifice {
                filter: creature_or_vehicle().you_control(),
            },
            // Rule 603.12: a reflexive trigger, its target chosen as it goes
            // on the stack.
            then: Some(Box::new(Effect::ReflexiveTrigger {
                targets: vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .controlled_by(ControllerFilter::Opponent),
                )],
                effect: Box::new(Effect::Destroy(Objects::Target(0))),
            })),
            otherwise: None,
        })
        .with_text("When this creature enters, you may sacrifice a creature or Vehicle. When you do, destroy target artifact an opponent controls."),
    )
}
