use crate::helpers::*;
use crate::ids::FINAL_STRIKE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Final Strike: As an additional cost to cast this spell, sacrifice a creature.
// Final Strike deals damage to target opponent or planeswalker equal to the sacrificed creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FINAL_STRIKE, "Final Strike", "{2}{B}{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::creature(),
        )))
        .spell(
            vec![opponent_or_planeswalker()],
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
