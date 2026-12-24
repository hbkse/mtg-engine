use crate::ids::AETHER_SPIKE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Aether Spike: Choose target spell. You get {E}{E} (two energy counters), then you may pay any amount of {E}. Counter that spell unless its controller pays {1} for each {E} paid this way.
pub fn card() -> CardDefinition {
    // Rule 118.12a. With no {E} paid, the cost is {0}, which the spell's
    // controller still chooses to pay or not.
    let unless_paid_for_each = |paid| Effect::PayOrElse {
        payer: PlayerRef::ControllerOfTarget(0),
        cost: ResolutionCost::ManaAmount { amount: paid },
        then: None,
        otherwise: Some(Box::new(Effect::counter(0))),
    };
    CardDefinition::instant(AETHER_SPIKE, "Aether Spike", "{1}{U}").spell(
        vec![TargetSpec::object(ObjectFilter::spell())],
        Effect::seq(vec![
            Effect::energy(PlayerRef::Controller, 2),
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::AnyAmountOfEnergy,
                then: Some(Box::new(unless_paid_for_each(Amount::X))),
                otherwise: Some(Box::new(unless_paid_for_each(Amount::Fixed(0)))),
            },
        ]),
    )
}
