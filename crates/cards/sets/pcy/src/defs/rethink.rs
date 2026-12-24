use crate::ids::RETHINK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Rethink: Counter target spell unless its controller pays {X}, where X is its mana value.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RETHINK, "Rethink", "{2}{U}").spell(
        vec![TargetSpec::spell()],
        // Rules 118.12 / 608.2h: X is read as the cost is asked for.
        Effect::PayOrElse {
            payer: PlayerRef::ControllerOfTarget(0),
            cost: ResolutionCost::ManaAmount {
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::ManaValue,
                },
            },
            then: None,
            otherwise: Some(Box::new(Effect::counter(0))),
        },
    )
}
