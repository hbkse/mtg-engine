use crate::ids::OVERRULE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Overrule: Counter target spell unless its controller pays {X}. You gain X life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(OVERRULE, "Overrule", "{X}{W}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            // Rule 118.12: {X} is this spell's X.
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::ManaAmount { amount: Amount::X },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::X,
            },
        ]),
    )
}
