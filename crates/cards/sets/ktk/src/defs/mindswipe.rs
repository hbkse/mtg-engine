use crate::ids::MINDSWIPE;

use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mindswipe: Counter target spell unless its controller pays {X}. Mindswipe deals X damage to that spell's controller.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MINDSWIPE, "Mindswipe", "{X}{U}{R}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::ManaAmount { amount: Amount::X },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                amount: Amount::X,
            },
        ]),
    )
}
