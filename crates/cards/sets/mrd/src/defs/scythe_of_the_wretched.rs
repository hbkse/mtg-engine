use crate::ids::SCYTHE_OF_THE_WRETCHED;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::event::EventKind;
use mtg_engine_core::target::EventRole;
use mtg_engine_core::target::ObjectFilter;

// Scythe of the Wretched: Equipped creature gets +2/+2.
// Whenever a creature dealt damage by equipped creature this turn dies, return that card to the battlefield under your control. Attach this Equipment to that creature.
// Equip {4}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SCYTHE_OF_THE_WRETCHED, "Scythe of the Wretched", "{2}")
.with_subtypes(&["Equipment"])
.with_ability(Ability::equip("{4}"))
.with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
.with_ability(Ability::triggered(Trigger::dies(ObjectFilter::creature().events_this_turn(EventFilter::new(EventKind::DamageDealt).source(ObjectFilter::attached()), EventRole::Object)), vec![], Effect::seq(vec![
    Effect::PutOntoBattlefield { what: Objects::Triggering, owner_controls: false, under: None, attached_to: None, tapped: false, counters: vec![] }.named("returned"),
    Effect::Attach { what: Objects::This, to: Objects::named("returned") },
])).with_text("Whenever a creature dealt damage by equipped creature this turn dies, return that card to the battlefield under your control. Attach this Equipment to that creature."))
}
