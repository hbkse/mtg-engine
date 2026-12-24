use crate::helpers::ice_age::only_if;
use crate::helpers::*;
use crate::ids::BALDUVIAN_HYDRA;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Balduvian Hydra: This creature enters with X +1/+0 counters on it.
// Remove a +1/+0 counter from this creature: Prevent the next 1 damage that would be dealt to it this turn.
// {R}{R}{R}: Put a +1/+0 counter on this creature. Activate only during your upkeep.
pub fn card() -> CardDefinition {
    let head = || CounterKind::power_toughness(1, 0);
    CardDefinition::creature(BALDUVIAN_HYDRA,"Balduvian Hydra","{X}{R}{R}",&["Hydra"],0,1)
.with_ability(Ability::Static(StaticAbility::EntersWithCounters { filter: ObjectFilter::attached_self(), counter: head(), count: Amount::X, condition: None }))
.with_ability(Ability::activated(vec![Cost::RemoveCounters { counter: head(), count: 1 }], vec![], Effect::prevent_next_damage_to_target(DamageTo::Each(ObjectFilter::attached_self()), Amount::Fixed(1))).with_text("Remove a +1/+0 counter from this creature: Prevent the next 1 damage that would be dealt to it this turn."))
.with_ability(only_if(Ability::activated(vec![mana("{R}{R}{R}")], vec![], put_counters(Objects::This, head(), 1)), Condition::All(vec![Condition::YourTurn, Condition::DuringStep(Step::Upkeep)])).with_text("{R}{R}{R}: Put a +1/+0 counter on this creature. Activate only during your upkeep."))
}
