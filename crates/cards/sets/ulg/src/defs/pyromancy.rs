use crate::helpers::*;
use crate::ids::PYROMANCY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Pyromancy: {3}, Discard a card at random: This enchantment deals damage to any target equal to the mana value of the discarded card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PYROMANCY, "Pyromancy", "{2}{R}{R}")
.with_ability(Ability::activated(vec![mana("{3}"), Cost::DiscardAtRandom], vec![TargetSpec::any_target()], Effect::DealDamage { from: Objects::This, to: DamageTo::Target(0), amount: Amount::Aggregate { over: Objects::PaidForCost, what: Aggregate::TotalManaValue } }).with_text("{3}, Discard a card at random: This enchantment deals damage to any target equal to the mana value of the discarded card."))
}
