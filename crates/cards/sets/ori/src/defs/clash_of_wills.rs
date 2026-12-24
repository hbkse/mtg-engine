use crate::ids::CLASH_OF_WILLS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Clash of Wills: Counter target spell unless its controller pays {X}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CLASH_OF_WILLS, "Clash of Wills", "{X}{U}").spell(
        vec![TargetSpec::spell()],
        // Rule 118.12: {X} is this spell's X, not the payer's choice.
        Effect::PayOrElse {
            payer: PlayerRef::ControllerOfTarget(0),
            cost: ResolutionCost::ManaAmount { amount: Amount::X },
            then: None,
            otherwise: Some(Box::new(Effect::counter(0))),
        },
    )
}
