use crate::helpers::*;
use crate::ids::SHAMBLING_SWARM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shambling Swarm: When this creature dies, distribute three -1/-1 counters among one, two, or three target creatures. For each -1/-1 counter you put on a creature this way, remove a -1/-1 counter from that creature at the beginning of the next end step.
pub fn card() -> CardDefinition {
    let on_it = EventFilter::new(EventKind::CountersPut)
        .object(ObjectFilter::permanent().among(Objects::Affected))
        .with(EventPredicate::Counter(CounterKind::MinusOneMinusOne));
    CardDefinition::creature(SHAMBLING_SWARM, "Shambling Swarm", "{1}{B}{B}{B}", &["Horror"], 3, 3)
    .with_ability(Ability::triggered(Trigger::this_dies(), vec![TargetSpec::creature().divided_among_at_most(3, 3)], Effect::seq(vec![
  Effect::PutCounters { on: Objects::EachTarget, counter: CounterKind::MinusOneMinusOne, count: Amount::Listings },
  // Rules 603.7c / 608.2h: as many as were put on each, fixed now.
  Effect::ForEachObject { what: Objects::EachTarget, effect: Box::new(Effect::seq(vec![
    Effect::call("it", Objects::Affected),
    Effect::call_amount("put", Amount::SumEvents { event: on_it, window: Window::ThisResolution }),
    at_next_end_step(Effect::RemoveCounters { from: Objects::named("it"), counter: CounterKind::MinusOneMinusOne, count: Amount::named("put") }),
    ])) },
  ])).with_text("When this creature dies, distribute three -1/-1 counters among one, two, or three target creatures. For each -1/-1 counter you put on a creature this way, remove a -1/-1 counter from that creature at the beginning of the next end step."))
}
