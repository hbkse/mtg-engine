use crate::helpers::*;
use crate::ids::SELFCRAFT_MECHAN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Selfcraft Mechan: When this creature enters, you may sacrifice an artifact. When you do, put a +1/+1 counter on target creature and draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SELFCRAFT_MECHAN,
        "Selfcraft Mechan",
        "{3}{U}",
        &["Robot", "Artificer"],
        3,
        4,
    )
    .also_type(Artifact)
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Sacrifice {
                filter: ObjectFilter::permanent().with_type(Artifact).you_control(),
            },
            // Rule 603.12: a reflexive trigger.
            then: Some(Box::new(Effect::ReflexiveTrigger {
                targets: vec![TargetSpec::creature()],
                effect: Box::new(Effect::seq(vec![
                    plus_one_counter_on(Objects::Target(0)),
                    Effect::draw(1),
                ])),
            })),
            otherwise: None,
        })
        .with_text("When this creature enters, you may sacrifice an artifact. When you do, put a +1/+1 counter on target creature and draw a card."),
    )
}
