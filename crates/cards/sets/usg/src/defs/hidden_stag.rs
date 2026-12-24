use crate::helpers::*;
use crate::ids::HIDDEN_STAG;
use mtg_engine_core::ability::{Ability, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Hidden Stag: Whenever an opponent plays a land, if this permanent is an enchantment, it becomes a 3/2 Elk Beast creature.
// Whenever you play a land, if this permanent is a creature, it becomes an enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HIDDEN_STAG, "Hidden Stag", "{1}{G}")
.with_ability(wakes(plays_land(Who::Opponent, ObjectFilter::permanent().with_type(CardType::Land)), becomes_creature(3, 2, &["Elk", "Beast"], vec![]), "Whenever an opponent plays a land, if this permanent is an enchantment, it becomes a 3/2 Elk Beast creature."))
.with_ability(Ability::triggered_if(plays_land(Who::You, ObjectFilter::permanent().with_type(CardType::Land)), this_is(CardType::Creature), vec![], becomes_enchantment()).with_text("Whenever you play a land, if this permanent is a creature, it becomes an enchantment."))
}
