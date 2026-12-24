use crate::helpers::*;
use crate::ids::ESSENCE_VORTEX;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Essence Vortex: Destroy target creature unless its controller pays life equal to its toughness. A creature destroyed this way can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ESSENCE_VORTEX, "Essence Vortex", "{1}{U}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::PayOrElse {
            payer: PlayerRef::ControllerOfTarget(0),
            cost: ResolutionCost::Life {
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Toughness,
                },
            },
            then: None,
            otherwise: Some(Box::new(Effect::destroy_no_regeneration(Objects::Target(
                0,
            )))),
        },
    )
}
