use crate::helpers::*;
use crate::ids::ARCHERY_TRAINING;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Archery Training: Enchant creature
// At the beginning of your upkeep, you may put an arrow counter on this Aura.
// Enchanted creature has "{T}: This creature deals X damage to target attacking or blocking creature, where X is the number of arrow counters on Archery Training."
pub fn card() -> CardDefinition {
    CardDefinition::aura(ARCHERY_TRAINING, "Archery Training", "{W}", ObjectFilter::creature())
.with_ability(may_add_counter_each_upkeep("arrow", "At the beginning of your upkeep, you may put an arrow counter on this Aura."))
// Rule 201.5: the counters on the Aura that grants the ability.
.with_ability(Ability::Static(StaticAbility::GrantAbility { filter: ObjectFilter::attached(), ability: Box::new(Ability::activated(vec![Cost::Tap], vec![TargetSpec::object(ObjectFilter::creature().in_combat())], Effect::DealDamage { from: Objects::This, to: DamageTo::Target(0), amount: Amount::Quantity { of: Objects::Matching(ObjectFilter::permanent().granting_source()), what: Quantity::Counters(named("arrow")) } }).with_text("{T}: This creature deals X damage to target attacking or blocking creature, where X is the number of arrow counters on Archery Training.")) }))
}
