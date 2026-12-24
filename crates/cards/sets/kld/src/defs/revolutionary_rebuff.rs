use crate::helpers::*;
use crate::ids::REVOLUTIONARY_REBUFF;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Revolutionary Rebuff: Counter target nonartifact spell unless its controller pays {2}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REVOLUTIONARY_REBUFF, "Revolutionary Rebuff", "{1}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell().not_type(CardType::Artifact),
        )],
        // Rule 118.12: "unless its controller pays".
        Effect::PayOrElse {
            payer: PlayerRef::ControllerOfTarget(0),
            cost: ResolutionCost::Mana {
                mana: cost("{2}"),
                life: 0,
            },
            then: None,
            otherwise: Some(Box::new(Effect::counter(0))),
        },
    )
}
