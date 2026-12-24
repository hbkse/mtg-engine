use crate::helpers::*;
use crate::ids::SPECTRAL_INTERFERENCE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spectral Interference: Counter target artifact or creature spell unless its controller pays {4}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPECTRAL_INTERFERENCE, "Spectral Interference", "{1}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell().any_type(&[CardType::Artifact, CardType::Creature]),
        )],
        // Rule 118.12: "unless its controller pays".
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
