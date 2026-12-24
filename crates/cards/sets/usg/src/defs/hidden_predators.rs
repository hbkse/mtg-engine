use crate::helpers::*;
use crate::ids::HIDDEN_PREDATORS;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Hidden Predators: When an opponent controls a creature with power 4 or greater, if this permanent is an enchantment, it becomes a 4/4 Beast creature.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HIDDEN_PREDATORS, "Hidden Predators", "{G}")
// Rule 603.8: a state trigger.
.with_ability(wakes(Trigger::State(one_exists(ObjectFilter::creature().opponent_controls().min_power(4))), becomes_creature(4, 4, &["Beast"], vec![]), "When an opponent controls a creature with power 4 or greater, if this permanent is an enchantment, it becomes a 4/4 Beast creature."))
}
