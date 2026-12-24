use crate::helpers::*;
use crate::ids::OPAL_ACROLITH;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Opal Acrolith: Whenever an opponent casts a creature spell, if this permanent is an enchantment, it becomes a 2/4 Soldier creature.
// {0}: This permanent becomes an enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(OPAL_ACROLITH, "Opal Acrolith", "{2}{W}")
.with_ability(wakes(Trigger::casts(Who::Opponent, ObjectFilter::spell().with_type(CardType::Creature)), becomes_creature(2, 4, &["Soldier"], vec![]), "Whenever an opponent casts a creature spell, if this permanent is an enchantment, it becomes a 2/4 Soldier creature."))
.with_ability(Ability::activated(vec![mana("{0}")], vec![], becomes_enchantment()).with_text("{0}: This permanent becomes an enchantment."))
}
