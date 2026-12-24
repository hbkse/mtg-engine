use crate::helpers::*;
use crate::ids::INCENDIARY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Incendiary: Enchant creature
// At the beginning of your upkeep, you may put a fuse counter on this Aura.
// When enchanted creature dies, this Aura deals X damage to any target, where X is the number of fuse counters on this Aura.
pub fn card() -> CardDefinition {
    CardDefinition::aura(INCENDIARY, "Incendiary", "{R}", ObjectFilter::creature())
.with_ability(may_add_counter_each_upkeep("fuse", "At the beginning of your upkeep, you may put a fuse counter on this Aura."))
.with_ability(Ability::triggered(Trigger::dies(ObjectFilter::attached()), vec![TargetSpec::any_target()], Effect::DealDamage { from: Objects::This, to: DamageTo::Target(0), amount: counters_on_this(named("fuse")) }).with_text("When enchanted creature dies, this Aura deals X damage to any target, where X is the number of fuse counters on this Aura."))
}
