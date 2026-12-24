use crate::helpers::*;
use crate::ids::OVERRIDE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::ResolutionCost;
use mtg_engine_core::target::TargetSpec;

// Override: Counter target spell unless its controller pays {1} for each artifact you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(OVERRIDE, "Override", "{2}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::PayOrElse {
            payer: PlayerRef::ControllerOfTarget(0),
            cost: ResolutionCost::ManaAmount {
                amount: artifacts_you_control(),
            },
            then: None,
            otherwise: Some(Box::new(Effect::counter(0))),
        },
    )
}
