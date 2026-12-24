use crate::helpers::*;
use crate::ids::LIFELINE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Lifeline: Whenever a creature dies, if another creature is on the battlefield, return the first card to the battlefield under its owner's control at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LIFELINE, "Lifeline", "{5}")
.with_ability(Ability::triggered_if(Trigger::dies(ObjectFilter::creature()), one_exists(ObjectFilter::creature()), vec![], at_next_end_step(Effect::PutOntoBattlefield { what: Objects::Triggering, owner_controls: true, under: None, attached_to: None, tapped: false, counters: vec![] })).with_text("Whenever a creature dies, if another creature is on the battlefield, return the first card to the battlefield under its owner's control at the beginning of the next end step."))
}
