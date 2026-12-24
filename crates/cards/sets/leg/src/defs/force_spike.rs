use crate::helpers::*;
use crate::ids::FORCE_SPIKE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Force Spike: Counter target spell unless its controller pays {1}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FORCE_SPIKE, "Force Spike", "{U}").spell(
        vec![TargetSpec::object(ObjectFilter::spell())],
        // Rule 118.12: "unless its controller pays".
        Effect::PayOrElse {
            payer: PlayerRef::ControllerOfTarget(0),
            cost: ResolutionCost::Mana {
                mana: cost("{1}"),
                life: 0,
            },
            then: None,
            otherwise: Some(Box::new(Effect::counter(0))),
        },
    )
}
