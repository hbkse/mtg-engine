use crate::helpers::*;
use crate::ids::EVASIVE_ACTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Evasive Action: Domain — Counter target spell unless its controller pays {1} for each basic land type among lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(EVASIVE_ACTION, "Evasive Action", "{1}{U}").spell(
        vec![TargetSpec::spell()],
        // Rule 118.12: the amount is counted as the spell resolves.
        Effect::PayOrElse {
            payer: PlayerRef::ControllerOfTarget(0),
            cost: ResolutionCost::ManaAmount { amount: domain() },
            then: None,
            otherwise: Some(Box::new(Effect::counter(0))),
        },
    )
}
