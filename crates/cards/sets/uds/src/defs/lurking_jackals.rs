use crate::helpers::*;
use crate::ids::LURKING_JACKALS;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, PlayerRef};

// Lurking Jackals: When an opponent has 10 or less life, if this permanent is an enchantment, it becomes a 3/2 Jackal creature.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LURKING_JACKALS, "Lurking Jackals", "{B}")
.with_ability(wakes(Trigger::State(Condition::Not(Box::new(Condition::AmountAtLeast { amount: Amount::LifeOf(PlayerRef::EachOpponent), n: 11 }))), becomes_creature(3, 2, &["Jackal"], vec![]), "When an opponent has 10 or less life, if this permanent is an enchantment, it becomes a 3/2 Jackal creature."))
}
