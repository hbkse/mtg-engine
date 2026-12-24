use crate::helpers::*;
use crate::ids::HEMOSYMBIC_MITE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hemosymbic Mite: Whenever this creature becomes tapped, another target creature you control gets +X/+X until end of turn, where X is this creature's power.
pub fn card() -> CardDefinition {
    let power = || {
        Amount::at_least_zero(Amount::Quantity {
            of: Objects::This,
            what: Quantity::Power,
        })
    };
    CardDefinition::creature(HEMOSYMBIC_MITE, "Hemosymbic Mite", "{G}", &["Mite"], 1, 1)
        .with_ability(
            Ability::triggered(
                Trigger::becomes_tapped(ObjectFilter::attached_self()),
                vec![TargetSpec::object(creatures_you_control().other())],
                Effect::Pump {
                    what: Objects::Target(0),
                    power: power(),
                    toughness: power(),
                },
            )
            .with_text(
                "Whenever this creature becomes tapped, another target creature you control gets +X/+X until end of turn, where X is this creature's power.",
            ),
        )
}
