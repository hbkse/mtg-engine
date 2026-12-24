use crate::helpers::*;
use crate::ids::OPAL_CARYATID;
use mtg_engine_core::ability::{Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Opal Caryatid: When an opponent casts a creature spell, if this permanent is an enchantment, it becomes a 2/2 Soldier creature.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(OPAL_CARYATID, "Opal Caryatid", "{W}")
.with_ability(wakes(Trigger::casts(Who::Opponent, ObjectFilter::spell().with_type(CardType::Creature)), becomes_creature(2, 2, &["Soldier"], vec![]), "When an opponent casts a creature spell, if this permanent is an enchantment, it becomes a 2/2 Soldier creature."))
}
