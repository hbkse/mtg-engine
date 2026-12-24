use crate::helpers::*;
use crate::ids::ION_STORM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Ion Storm: {1}{R}, Remove a +1/+1 counter or a charge counter from a permanent you control: This enchantment deals 2 damage to any target.
pub fn card() -> CardDefinition {
    let remove =
        |counter| Cost::remove_counters_from(ObjectFilter::permanent().you_control(), counter, 1);
    CardDefinition::enchantment(ION_STORM, "Ion Storm", "{2}{R}")
.with_ability(Ability::activated(vec![mana("{1}{R}"), Cost::OneOf(vec![remove(CounterKind::PlusOnePlusOne), remove(named("charge"))])], vec![TargetSpec::any_target()], Effect::damage(2, DamageTo::Target(0))).with_text("{1}{R}, Remove a +1/+1 counter or a charge counter from a permanent you control: This enchantment deals 2 damage to any target."))
}
