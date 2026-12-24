use crate::helpers::*;
use crate::ids::SPARKTONGUE_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Sparktongue Dragon: Flying
// When this creature enters, you may pay {2}{R}. When you do, it deals 3 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPARKTONGUE_DRAGON,
        "Sparktongue Dragon",
        "{3}{R}{R}",
        &["Dragon"],
        3,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        // Rule 603.12: "when you do" is a reflexive trigger.
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Mana {
                mana: cost("{2}{R}"),
                life: 0,
            },
            then: Some(Box::new(Effect::ReflexiveTrigger {
                targets: vec![TargetSpec::any_target()],
                effect: Box::new(Effect::damage(3, 0)),
            })),
            otherwise: None,
        })
        .with_text("When this creature enters, you may pay {2}{R}. When you do, it deals 3 damage to any target."),
    )
}
