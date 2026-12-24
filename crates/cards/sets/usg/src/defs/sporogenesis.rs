use crate::helpers::*;
use crate::ids::SPOROGENESIS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sporogenesis: At the beginning of your upkeep, you may put a fungus counter on target nontoken creature.
// Whenever a creature with a fungus counter on it dies, create a 1/1 green Saproling creature token for each fungus counter on that creature.
// When this enchantment leaves the battlefield, remove all fungus counters from all creatures.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SPOROGENESIS, "Sporogenesis", "{3}{G}")
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![TargetSpec::object(ObjectFilter::creature().token(false))], Effect::Optional { effect: Box::new(put_counters(Objects::Target(0), named("fungus"), 1)) }).with_text("At the beginning of your upkeep, you may put a fungus counter on target nontoken creature."))
.with_ability(Ability::triggered(Trigger::dies(ObjectFilter::creature().with_counter(named("fungus"))), vec![], Effect::create_tokens_for(PlayerRef::Controller, token("tsp", token_ids::SAPROLING), Amount::Quantity { of: Objects::Triggering, what: Quantity::Counters(named("fungus")) })).with_text("Whenever a creature with a fungus counter on it dies, create a 1/1 green Saproling creature token for each fungus counter on that creature."))
.with_ability(Ability::triggered(Trigger::this_leaves(), vec![], Effect::ForEachObject { what: Objects::Matching(ObjectFilter::creature().with_counter(named("fungus"))), effect: Box::new(Effect::RemoveCounters { from: Objects::Affected, counter: named("fungus"), count: Amount::Quantity { of: Objects::Affected, what: Quantity::Counters(named("fungus")) } }) }).with_text("When this enchantment leaves the battlefield, remove all fungus counters from all creatures."))
}
