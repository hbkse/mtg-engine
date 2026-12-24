use crate::helpers::*;
use crate::ids::MOLTEN_HYDRA;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Molten Hydra: {1}{R}{R}: Put a +1/+1 counter on this creature.
// {T}, Remove all +1/+1 counters from this creature: It deals damage to any target equal to the number of +1/+1 counters removed this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MOLTEN_HYDRA, "Molten Hydra", "{1}{R}", &["Hydra"], 1, 1)
.with_ability(Ability::activated(vec![mana("{1}{R}{R}")], vec![], Effect::plus_one_counters_on_self(1)).with_text("{1}{R}{R}: Put a +1/+1 counter on this creature."))
// Rules 122.1 / 107.3c: X is all its counters as it's activated, not a number of its controller's choice.
.with_ability(Ability::activated(vec![Cost::Tap, Cost::RemoveXCounters(CounterKind::PlusOnePlusOne)], vec![TargetSpec::any_target()], Effect::DealDamage { from: Objects::This, to: DamageTo::Target(0), amount: Amount::X }).with_x_is(counters_on_this(CounterKind::PlusOnePlusOne)).with_text("{T}, Remove all +1/+1 counters from this creature: It deals damage to any target equal to the number of +1/+1 counters removed this way."))
}
