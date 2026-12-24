use crate::helpers::*;
use crate::ids::WITHDRAW;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Withdraw: Return target creature to its owner's hand. Then return another target creature to its owner's hand unless its controller pays {1}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WITHDRAW, "Withdraw", "{U}{U}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::creature().different_from_target(0),
        ],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            // Rule 118.12: asked as the spell resolves.
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(1),
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::ReturnToHand(Objects::Target(1)))),
            },
        ]),
    )
}
