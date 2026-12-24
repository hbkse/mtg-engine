use crate::ids::LIVING_INFERNO;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Living Inferno: {T}: This creature deals damage equal to its power divided as you choose among any number of target creatures. Each of those creatures deals damage equal to its power to this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIVING_INFERNO,
        "Living Inferno",
        "{6}{R}{R}",
        &["Elemental"],
        8,
        5,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            // Rule 601.2d: the division is announced with the targets.
            vec![TargetSpec::creature().any_number().divided_amount(Amount::Quantity {
                of: Objects::This,
                what: Quantity::Power,
            })],
            Effect::seq(vec![
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::EachTarget,
                    amount: Amount::Listings,
                },
                // Rules 120.4a / 603.2c: each of those creatures deals its own
                // power at the same time, one damage event.
                Effect::DealDamage {
                    from: Objects::EachTarget,
                    to: DamageTo::Each(ObjectFilter::attached_self()),
                    amount: Amount::Quantity {
                        of: Objects::DamageSource,
                        what: Quantity::Power,
                    },
                },
            ]),
        )
        .with_text("{T}: This creature deals damage equal to its power divided as you choose among any number of target creatures. Each of those creatures deals damage equal to its power to this creature."),
    )
}
