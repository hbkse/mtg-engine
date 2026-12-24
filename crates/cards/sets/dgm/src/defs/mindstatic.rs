use crate::helpers::*;
use crate::ids::MINDSTATIC;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Mindstatic: Counter target spell unless its controller pays {6}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MINDSTATIC, "Mindstatic", "{3}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::PayOrElse {
            payer: PlayerRef::ControllerOfTarget(0),
            cost: ResolutionCost::Mana {
                mana: cost("{6}"),
                life: 0,
            },
            then: None,
            otherwise: Some(Box::new(Effect::counter(0))),
        },
    )
}
