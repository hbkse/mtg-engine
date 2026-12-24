use crate::helpers::*;
use crate::ids::PREDATORS_RAPPORT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::TargetSpec;

// Predator's Rapport: Choose target creature you control. You gain life equal to that creature's power plus its toughness.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PREDATORS_RAPPORT, "Predator's Rapport", "{2}{G}").spell(
        vec![TargetSpec::object(creatures_you_control())],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Minus(
                Box::new(Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Power,
                }),
                Box::new(Amount::Scaled(
                    Box::new(Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::Toughness,
                    }),
                    -1,
                )),
            ),
        },
    )
}
