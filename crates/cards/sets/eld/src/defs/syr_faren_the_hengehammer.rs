use crate::ids::SYR_FAREN_THE_HENGEHAMMER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Syr Faren, the Hengehammer: Whenever Syr Faren attacks, another target attacking creature gets +X/+X until end of turn, where X is Syr Faren's power.
pub fn card() -> CardDefinition {
    // Ruling / rule 107.1b: a negative power gives +0/+0.
    let x = || {
        Amount::at_least_zero(Amount::Quantity {
            of: Objects::This,
            what: Quantity::Power,
        })
    };
    CardDefinition::creature(
        SYR_FAREN_THE_HENGEHAMMER,
        "Syr Faren, the Hengehammer",
        "{G}{G}",
        &["Human", "Knight"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(ObjectFilter::creature().attacking().other())],
            Effect::Pump {
                what: Objects::Target(0),
                power: x(),
                toughness: x(),
            },
        )
        .with_text("Whenever Syr Faren attacks, another target attacking creature gets +X/+X until end of turn, where X is Syr Faren's power."),
    )
}
