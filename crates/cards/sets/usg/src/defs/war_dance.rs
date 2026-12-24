use crate::helpers::*;
use crate::ids::WAR_DANCE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// War Dance: At the beginning of your upkeep, you may put a verse counter on this enchantment.
// Sacrifice this enchantment: Target creature gets +X/+X until end of turn, where X is the number of verse counters on this enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WAR_DANCE, "War Dance", "{G}")
.with_ability(may_add_counter_each_upkeep("verse", "At the beginning of your upkeep, you may put a verse counter on this enchantment."))
.with_ability(Ability::activated(vec![Cost::SacrificeThis], vec![TargetSpec::creature()], Effect::Pump { what: Objects::Target(0), power: counters_on_this(named("verse")), toughness: counters_on_this(named("verse")) }).with_text("Sacrifice this enchantment: Target creature gets +X/+X until end of turn, where X is the number of verse counters on this enchantment."))
}
