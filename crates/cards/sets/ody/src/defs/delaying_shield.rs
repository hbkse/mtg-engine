use crate::helpers::*;
use crate::ids::DELAYING_SHIELD;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// Delaying Shield: If damage would be dealt to you, put that many delay counters on this enchantment instead.
// At the beginning of your upkeep, remove all delay counters from this enchantment. For each delay counter removed this way, you lose 1 life unless you pay {1}{W}.
pub fn card() -> CardDefinition {
    let delay = || named("delay");
    CardDefinition::enchantment(DELAYING_SHIELD, "Delaying Shield", "{3}{W}")
    // Rule 614.1a: replaced, not prevented.
    .with_ability(Ability::Static(StaticAbility::Replace { event: ProposedEvent::damage_to_player(Who::You, None, None), instead: Instead::Effect(Box::new(Effect::PutCounters { on: Objects::This, counter: delay(), count: Amount::EventAmount })) }))
    .with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], Effect::seq(vec![
  Effect::RemoveCounters { from: Objects::This, counter: delay(), count: Amount::Quantity { of: Objects::This, what: Quantity::Counters(delay()) } }.named("removed"),
  Effect::Repeat { times: Amount::named("removed"), effect: Box::new(unless_paid(PlayerRef::Controller, mana_to_pay("{1}{W}"), lose(1, PlayerRef::Controller))) },
  ])).with_text("At the beginning of your upkeep, remove all delay counters from this enchantment. For each delay counter removed this way, you lose 1 life unless you pay {1}{W}."))
}
