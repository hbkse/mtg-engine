use crate::helpers::*;
use crate::ids::LILTING_REFRAIN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Lilting Refrain: At the beginning of your upkeep, you may put a verse counter on this enchantment.
// Sacrifice this enchantment: Counter target spell unless its controller pays {X}, where X is the number of verse counters on this enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LILTING_REFRAIN, "Lilting Refrain", "{1}{U}")
.with_ability(may_add_counter_each_upkeep("verse", "At the beginning of your upkeep, you may put a verse counter on this enchantment."))
.with_ability(Ability::activated(vec![Cost::SacrificeThis], vec![TargetSpec::spell()], Effect::PayOrElse { payer: PlayerRef::ControllerOfTarget(0), cost: ResolutionCost::ManaAmount { amount: counters_on_this(named("verse")) }, then: None, otherwise: Some(Box::new(Effect::counter(0))) }).with_text("Sacrifice this enchantment: Counter target spell unless its controller pays {X}, where X is the number of verse counters on this enchantment."))
}
