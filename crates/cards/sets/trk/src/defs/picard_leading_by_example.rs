use crate::helpers::*;
use crate::ids::PICARD_LEADING_BY_EXAMPLE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Picard, Leading by Example: {1}, {T}: Another target creature gets +X/+X until end of turn, where X is Picard's power. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PICARD_LEADING_BY_EXAMPLE,
        "Picard, Leading by Example",
        "{1}{W}",
        &["Human", "Officer"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{1}"), Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().other())],
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::at_least_zero(Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                }),
                toughness: Amount::at_least_zero(Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                }),
            },
        )
        .with_text("{1}, {T}: Another target creature gets +X/+X until end of turn, where X is Picard's power. Activate only as a sorcery."),
    )
}
