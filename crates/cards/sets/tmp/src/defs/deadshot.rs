use crate::ids::DEADSHOT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Deadshot: Tap target creature. It deals damage equal to its power to another target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEADSHOT, "Deadshot", "{3}{R}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::object(ObjectFilter::creature().other_than_target(0)),
        ],
        Effect::seq(vec![
            Effect::Tap(Objects::Target(0)),
            Effect::DealDamage {
                from: Objects::Target(0),
                to: DamageTo::Target(1),
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Power,
                },
            },
        ]),
    )
}
