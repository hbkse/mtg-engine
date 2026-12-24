use crate::helpers::*;
use crate::ids::SCATTER_RAY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Scatter Ray: Counter target artifact or creature spell unless its controller pays {4}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SCATTER_RAY, "Scatter Ray", "{1}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell().any_type(&[CardType::Artifact, CardType::Creature]),
        )],
        Effect::PayOrElse {
            payer: PlayerRef::ControllerOfTarget(0),
            cost: ResolutionCost::Mana {
                mana: cost("{4}"),
                life: 0,
            },
            then: None,
            otherwise: Some(Box::new(Effect::counter(0))),
        },
    )
}
