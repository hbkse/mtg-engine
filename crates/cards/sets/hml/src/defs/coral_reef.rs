use crate::helpers::*;
use crate::ids::CORAL_REEF;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Coral Reef: This enchantment enters with four polyp counters on it.
// Sacrifice an Island: Put two polyp counters on this enchantment.
// {U}, Tap an untapped blue creature you control, Remove a polyp counter from this enchantment: Put a +0/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CORAL_REEF,"Coral Reef","{U}{U}")
.with_ability(Ability::Static(StaticAbility::EntersWithCounters { filter: ObjectFilter::attached_self(), counter: named("polyp"), count: Amount::Fixed(4), condition: None }))
.with_ability(Ability::activated(vec![Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Island").you_control())], vec![], put_counters(Objects::This, named("polyp"), 2)).with_text("Sacrifice an Island: Put two polyp counters on this enchantment."))
.with_ability(Ability::activated(vec![mana("{U}"), Cost::tap_matching(creatures_you_control().color(Color::Blue).tapped(false), 1), Cost::RemoveCounters { counter: named("polyp"), count: 1 }], vec![TargetSpec::creature()], put_counters(Objects::Target(0), CounterKind::power_toughness(0, 1), 1)).with_text("{U}, Tap an untapped blue creature you control, Remove a polyp counter from this enchantment: Put a +0/+1 counter on target creature."))
}
