use crate::helpers::*;
use crate::ids::SMOKESTACK;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Smokestack: At the beginning of your upkeep, you may put a soot counter on this artifact.
// At the beginning of each player's upkeep, that player sacrifices a permanent of their choice for each soot counter on this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SMOKESTACK, "Smokestack", "{4}")
.with_ability(may_add_counter_each_upkeep("soot", "At the beginning of your upkeep, you may put a soot counter on this artifact."))
.with_ability(Ability::triggered(Trigger::step_begins(Step::Upkeep, Who::Any), vec![], Effect::PlayerSacrifices { player: PlayerRef::Triggering, filter: ObjectFilter::permanent(), count: counters_on_this(named("soot")) }).with_text("At the beginning of each player's upkeep, that player sacrifices a permanent of their choice for each soot counter on this artifact."))
}
