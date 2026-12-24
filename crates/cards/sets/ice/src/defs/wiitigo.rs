use crate::helpers::*;
use crate::ids::WIITIGO;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Wiitigo: This creature enters with six +1/+1 counters on it.
// At the beginning of your upkeep, put a +1/+1 counter on this creature if it has blocked or been blocked since your last upkeep. Otherwise, remove a +1/+1 counter from it.
pub fn card() -> CardDefinition {
    let did = |kind| Condition::Happened {
        event: EventFilter::new(kind).object(ObjectFilter::attached_self()),
        window: Window::SinceYourLastUpkeep,
    };
    CardDefinition::creature(WIITIGO,"Wiitigo","{3}{G}{G}{G}",&["Yeti"],0,0)
.with_ability(Ability::Static(StaticAbility::EntersWithCounters { filter: ObjectFilter::attached_self(), counter: CounterKind::PlusOnePlusOne, count: Amount::Fixed(6), condition: None }))
.with_ability(
// Rule 503.1: since your last upkeep began.
Ability::triggered(Trigger::your_upkeep(), vec![], Effect::if_else(Condition::Any(vec![did(EventKind::Blocks), Condition::Happened { event: EventFilter::new(EventKind::Blocks).with(EventPredicate::BlockedCreature(ObjectFilter::attached_self())), window: Window::SinceYourLastUpkeep }]), plus_one(Objects::This, 1), Effect::RemoveCounters { from: Objects::This, counter: CounterKind::PlusOnePlusOne, count: Amount::Fixed(1) })).with_text("At the beginning of your upkeep, put a +1/+1 counter on this creature if it has blocked or been blocked since your last upkeep. Otherwise, remove a +1/+1 counter from it."))
}
