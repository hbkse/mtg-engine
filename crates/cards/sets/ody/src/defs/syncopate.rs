use crate::ids::SYNCOPATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Syncopate: Counter target spell unless its controller pays {X}. If that spell is countered this way, exile it instead of putting it into its owner's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SYNCOPATE, "Syncopate", "{X}{U}").spell(
        vec![TargetSpec::spell()],
        // Rule 118.12: {X} is this spell's X.
        Effect::PayOrElse {
            payer: PlayerRef::ControllerOfTarget(0),
            cost: ResolutionCost::ManaAmount { amount: Amount::X },
            then: None,
            otherwise: Some(Box::new(Effect::Counter {
                target: Objects::Target(0),
                exile_instead: Some(ObjectFilter::spell()),
            })),
        },
    )
}
