use crate::helpers::*;
use crate::ids::DUTIFUL_REPLICATOR;
use mtg_engine_core::ability::{Ability, CopyExceptions};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dutiful Replicator: When this creature enters, you may pay {1}. When you do, create a token that's a copy of target token you control not named Dutiful Replicator.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DUTIFUL_REPLICATOR, "Dutiful Replicator", "{3}", &["Assembly-Worker"], 3, 2)
        .also_type(CardType::Artifact)
        .with_ability(Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Mana { mana: cost("{1}"), life: 0 },
            // Rule 603.12: the target is chosen once it's paid.
            then: Some(Box::new(Effect::ReflexiveTrigger {
                targets: vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .token(true)
                        .you_control()
                        .except(ObjectFilter::permanent().named("Dutiful Replicator")),
                )],
                effect: Box::new(token_copy(Objects::Target(0), CopyExceptions::default())),
            })),
            otherwise: None,
        }).with_text("When this creature enters, you may pay {1}. When you do, create a token that's a copy of target token you control not named Dutiful Replicator."))
}
