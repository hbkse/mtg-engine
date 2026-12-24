use crate::helpers::ice_age::only_if;
use crate::helpers::*;
use crate::ids::DWARVEN_ARMORY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Dwarven Armory: {2}, Sacrifice a land: Put a +2/+2 counter on target creature. Activate only during any upkeep step.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DWARVEN_ARMORY,"Dwarven Armory","{2}{R}{R}")
.with_ability(only_if(Ability::activated(vec![mana("{2}"), Cost::SacrificeMatching(ObjectFilter::permanent().with_type(CardType::Land).you_control())], vec![TargetSpec::creature()], put_counters(Objects::Target(0), CounterKind::power_toughness(2, 2), 1)), Condition::DuringStep(Step::Upkeep)).with_text("{2}, Sacrifice a land: Put a +2/+2 counter on target creature. Activate only during any upkeep step."))
}
