use crate::ids::SHRAPNEL_SLINGER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shrapnel Slinger: When this creature enters, you may sacrifice a creature. When you do, destroy target artifact an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHRAPNEL_SLINGER,
        "Shrapnel Slinger",
        "{1}{R}",
        &["Phyrexian", "Beast"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Sacrifice {
                filter: ObjectFilter::creature(),
            },
            // Rule 603.12: "when you do".
            then: Some(Box::new(Effect::ReflexiveTrigger {
                targets: vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .opponent_controls(),
                )],
                effect: Box::new(Effect::Destroy(Objects::Target(0))),
            })),
            otherwise: None,
        })
        .with_text("When this creature enters, you may sacrifice a creature. When you do, destroy target artifact an opponent controls."),
    )
}
