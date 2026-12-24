use crate::helpers::*;
use crate::ids::HIDDEN_ANCIENTS;
use mtg_engine_core::ability::{Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Hidden Ancients: When an opponent casts an enchantment spell, if this permanent is an enchantment, it becomes a 5/5 Treefolk creature.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HIDDEN_ANCIENTS, "Hidden Ancients", "{1}{G}")
.with_ability(wakes(Trigger::casts(Who::Opponent, ObjectFilter::spell().with_type(CardType::Enchantment)), becomes_creature(5, 5, &["Treefolk"], vec![]), "When an opponent casts an enchantment spell, if this permanent is an enchantment, it becomes a 5/5 Treefolk creature."))
}
