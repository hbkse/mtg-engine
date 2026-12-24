use crate::ids::STANDSTILL;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Standstill: When a player casts a spell, sacrifice this enchantment. If you do, each of that player's opponents draws three cards.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(STANDSTILL, "Standstill", "{1}{U}")
    .with_ability(Ability::triggered(Trigger::casts(Who::Any, ObjectFilter::spell()), vec![], Effect::seq(vec![
  Effect::sacrifice(Objects::This),
  Effect::when(Condition::YouSacrificedThisWay, Effect::DrawCards { player: PlayerRef::EachOtherThanTriggering, count: Amount::Fixed(3) }),
  ])).with_text("When a player casts a spell, sacrifice this enchantment. If you do, each of that player's opponents draws three cards."))
}
