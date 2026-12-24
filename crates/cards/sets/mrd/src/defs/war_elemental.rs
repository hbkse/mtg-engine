use crate::ids::WAR_ELEMENTAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::object::CounterKind;

// War Elemental: When this creature enters, sacrifice it unless an opponent was dealt damage this turn.
// Whenever an opponent is dealt damage, put that many +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WAR_ELEMENTAL, "War Elemental", "{R}{R}{R}", &["Elemental"], 1, 1)
.with_ability(Ability::when_enters(Effect::when(Condition::Not(Box::new(Condition::happened_this_turn(EventFilter::player_dealt_damage(Who::Opponent, None)))), Effect::sacrifice(Objects::This))).with_text("When this creature enters, sacrifice it unless an opponent was dealt damage this turn."))
.with_ability(Ability::triggered(Trigger::player_dealt_damage(Who::Opponent, None), vec![], Effect::PutCounters { on: Objects::This, counter: CounterKind::PlusOnePlusOne, count: Amount::EventAmount }).with_text("Whenever an opponent is dealt damage, put that many +1/+1 counters on this creature."))
}
