use crate::ids::EXCISE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Excise: Exile target attacking creature unless its controller pays {X}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(EXCISE, "Excise", "{X}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().attacking())],
        // Rule 118.12: "unless its controller pays", asked on resolution.
        Effect::PayOrElse {
            payer: PlayerRef::ControllerOfTarget(0),
            cost: ResolutionCost::ManaAmount { amount: Amount::X },
            then: None,
            otherwise: Some(Box::new(Effect::exile(Objects::Target(0)))),
        },
    )
}
