use crate::helpers::*;
use crate::ids::SURGESPANNER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Surgespanner: Whenever this creature becomes tapped, you may pay {1}{U}. If you do, return target permanent to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SURGESPANNER,
        "Surgespanner",
        "{2}{U}{U}",
        &["Merfolk", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![TargetSpec::permanent()],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}{U}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::ReturnToHand(Objects::Target(0)))),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature becomes tapped, you may pay {1}{U}. If you do, return target permanent to its owner's hand."),
    )
}
