use crate::helpers::*;
use crate::ids::DAHAR_MASTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Dahar Master: When this creature enters, you may sacrifice another nonland permanent. When you do, this creature deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DAHAR_MASTER, "Dahar Master", "{3}{R}", &["Klingon", "Warrior"], 4, 3)
        .with_ability(
            Ability::when_enters(Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: nonland_permanent().you_control().other(),
                },
                // Rule 603.12: a reflexive trigger.
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::any_target()],
                    effect: Box::new(Effect::damage(2, 0)),
                })),
                otherwise: None,
            })
            .with_text("When this creature enters, you may sacrifice another nonland permanent. When you do, this creature deals 2 damage to any target."),
        )
}
