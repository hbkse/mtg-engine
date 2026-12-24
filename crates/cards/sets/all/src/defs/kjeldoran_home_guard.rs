use crate::helpers::*;
use crate::ids::KJELDORAN_HOME_GUARD;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Kjeldoran Home Guard: At end of combat, if this creature attacked or blocked this combat, put a -0/-1 counter on this creature and create a 0/1 white Deserter creature token.
pub fn card() -> CardDefinition {
    let happened = |kind| Condition::Happened {
        event: EventFilter::new(kind).object(ObjectFilter::attached_self()),
        window: Window::ThisCombat,
    };
    CardDefinition::creature(KJELDORAN_HOME_GUARD,"Kjeldoran Home Guard","{3}{W}",&["Human","Soldier"],1,6)
.with_ability(
// No Scryfall token set prints this Deserter.
Ability::triggered_if(Trigger::step_begins(Step::EndOfCombat, Who::Any), Condition::Any(vec![happened(EventKind::Attacked), happened(EventKind::Blocks)]), vec![], Effect::seq(vec![put_counters(Objects::This, CounterKind::power_toughness(0, -1), 1), Effect::create_tokens(CardDefinition::creature_token("Deserter", &[Color::White], &["Deserter"], 0, 1), 1)])).with_text("At end of combat, if this creature attacked or blocked this combat, put a -0/-1 counter on this creature and create a 0/1 white Deserter creature token."))
}
