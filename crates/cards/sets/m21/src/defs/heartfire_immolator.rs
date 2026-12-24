use crate::helpers::*;
use crate::ids::HEARTFIRE_IMMOLATOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Heartfire Immolator: Prowess. {R}, Sacrifice this creature: It deals damage equal to its power to target creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEARTFIRE_IMMOLATOR,
        "Heartfire Immolator",
        "{1}{R}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(Ability::prowess())
    .with_ability(Ability::activated(
        vec![mana("{R}"), Cost::SacrificeThis],
        vec![TargetSpec::creature_or_planeswalker()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Power,
            },
        },
    ).with_text("{R}, Sacrifice this creature: It deals damage equal to its power to target creature or planeswalker."))
}
