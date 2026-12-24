use crate::helpers::*;
use crate::ids::OPAL_AVENGER;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, PlayerRef};

// Opal Avenger: When you have 10 or less life, if this permanent is an enchantment, it becomes a 3/5 Soldier creature.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(OPAL_AVENGER, "Opal Avenger", "{2}{W}")
// Rule 603.8: a state trigger.
.with_ability(wakes(Trigger::State(Condition::Not(Box::new(Condition::AmountAtLeast { amount: Amount::LifeOf(PlayerRef::Controller), n: 11 }))), becomes_creature(3, 5, &["Soldier"], vec![]), "When you have 10 or less life, if this permanent is an enchantment, it becomes a 3/5 Soldier creature."))
}
