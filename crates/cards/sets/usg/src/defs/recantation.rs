use crate::helpers::*;
use crate::ids::RECANTATION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Recantation: At the beginning of your upkeep, you may put a verse counter on this enchantment.
// {U}, Sacrifice this enchantment: Return up to X target permanents to their owners' hands, where X is the number of verse counters on this enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RECANTATION, "Recantation", "{3}{U}{U}")
.with_ability(may_add_counter_each_upkeep("verse", "At the beginning of your upkeep, you may put a verse counter on this enchantment."))
.with_ability(Ability::activated(vec![mana("{U}"), Cost::SacrificeThis], vec![TargetSpec::permanent().up_to(counters_on_this(named("verse")))], Effect::ReturnToHand(Objects::EachTarget)).with_text("{U}, Sacrifice this enchantment: Return up to X target permanents to their owners' hands, where X is the number of verse counters on this enchantment."))
}
