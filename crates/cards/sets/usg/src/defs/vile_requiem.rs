use crate::helpers::*;
use crate::ids::VILE_REQUIEM;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vile Requiem: At the beginning of your upkeep, you may put a verse counter on this enchantment.
// {1}{B}, Sacrifice this enchantment: Destroy up to X target nonblack creatures, where X is the number of verse counters on this enchantment. They can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(VILE_REQUIEM, "Vile Requiem", "{2}{B}{B}")
.with_ability(may_add_counter_each_upkeep("verse", "At the beginning of your upkeep, you may put a verse counter on this enchantment."))
.with_ability(Ability::activated(vec![mana("{1}{B}"), Cost::SacrificeThis], vec![TargetSpec::object(ObjectFilter::creature().not_color(Color::Black)).up_to(counters_on_this(named("verse")))], Effect::destroy_no_regeneration(Objects::EachTarget)).with_text("{1}{B}, Sacrifice this enchantment: Destroy up to X target nonblack creatures, where X is the number of verse counters on this enchantment. They can't be regenerated."))
}
