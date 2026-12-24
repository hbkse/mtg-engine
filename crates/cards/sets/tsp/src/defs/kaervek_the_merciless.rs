use crate::ids::KAERVEK_THE_MERCILESS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kaervek the Merciless: Whenever an opponent casts a spell, Kaervek deals damage equal to that spell's mana value to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KAERVEK_THE_MERCILESS,
        "Kaervek the Merciless",
        "{5}{B}{R}",
        &["Human", "Shaman"],
        5,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Opponent, ObjectFilter::spell()),
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::ManaValue,
                },
            },
        )
        .with_text("Whenever an opponent casts a spell, Kaervek deals damage equal to that spell's mana value to any target."),
    )
}
