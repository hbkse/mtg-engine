use crate::ids::FLING;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fling: As an additional cost to cast this spell, sacrifice a creature.
// Fling deals damage equal to the sacrificed creature's power to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FLING, "Fling", "{1}{R}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::creature(),
        )))
        .spell(
            vec![TargetSpec::any_target()],
            // Rule 608.2h: its power as it last existed.
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Aggregate {
                    over: Objects::PaidForCost,
                    what: Aggregate::TotalPowerAsLastExisted,
                },
            },
        )
}
