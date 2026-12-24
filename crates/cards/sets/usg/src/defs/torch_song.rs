use crate::helpers::*;
use crate::ids::TORCH_SONG;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Torch Song: At the beginning of your upkeep, you may put a verse counter on this enchantment.
// {2}{R}, Sacrifice this enchantment: It deals X damage to any target, where X is the number of verse counters on this enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TORCH_SONG, "Torch Song", "{2}{R}")
.with_ability(may_add_counter_each_upkeep("verse", "At the beginning of your upkeep, you may put a verse counter on this enchantment."))
.with_ability(Ability::activated(vec![mana("{2}{R}"), Cost::SacrificeThis], vec![TargetSpec::any_target()], Effect::DealDamage { from: Objects::This, to: DamageTo::Target(0), amount: counters_on_this(named("verse")) }).with_text("{2}{R}, Sacrifice this enchantment: It deals X damage to any target, where X is the number of verse counters on this enchantment."))
}
