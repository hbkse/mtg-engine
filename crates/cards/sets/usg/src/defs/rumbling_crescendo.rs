use crate::helpers::*;
use crate::ids::RUMBLING_CRESCENDO;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rumbling Crescendo: At the beginning of your upkeep, you may put a verse counter on this enchantment.
// {R}, Sacrifice this enchantment: Destroy up to X target lands, where X is the number of verse counters on this enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RUMBLING_CRESCENDO, "Rumbling Crescendo", "{3}{R}{R}")
.with_ability(may_add_counter_each_upkeep("verse", "At the beginning of your upkeep, you may put a verse counter on this enchantment."))
.with_ability(Ability::activated(vec![mana("{R}"), Cost::SacrificeThis], vec![TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land)).up_to(counters_on_this(named("verse")))], Effect::Destroy(Objects::EachTarget)).with_text("{R}, Sacrifice this enchantment: Destroy up to X target lands, where X is the number of verse counters on this enchantment."))
}
