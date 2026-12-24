use crate::helpers::opponents_creature;
use crate::ids::UNDERCITY_ELIMINATOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Undercity Eliminator: When this creature enters, you may sacrifice an artifact or creature. When you do, exile target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(UNDERCITY_ELIMINATOR, "Undercity Eliminator", "{3}{B}{B}", &["Gorgon", "Assassin"], 3, 3)
        .with_ability(
            Ability::when_enters(Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::permanent()
                        .any_type(&[CardType::Artifact, CardType::Creature])
                        .you_control(),
                },
                // Rule 603.12: a reflexive trigger.
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::object(opponents_creature())],
                    effect: Box::new(Effect::exile(Objects::Target(0))),
                })),
                otherwise: None,
            })
            .with_text("When this creature enters, you may sacrifice an artifact or creature. When you do, exile target creature an opponent controls."),
        )
}
