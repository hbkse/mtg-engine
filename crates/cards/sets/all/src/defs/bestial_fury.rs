use crate::helpers::ice_age::draw_next_upkeep;
use crate::helpers::*;
use crate::ids::BESTIAL_FURY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Bestial Fury: Enchant creature
// When this Aura enters, draw a card at the beginning of the next turn's upkeep.
// Whenever enchanted creature becomes blocked, it gets +4/+0 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::aura(BESTIAL_FURY,"Bestial Fury","{2}{R}",ObjectFilter::creature())
.with_ability(Ability::triggered(Trigger::this_enters(), vec![], draw_next_upkeep()).with_text("When this Aura enters, draw a card at the beginning of the next turn's upkeep."))
.with_ability(Ability::triggered(Trigger::BecomesBlocked { what: ObjectFilter::attached(), each_creature: false, by: None }, vec![], pump_and_grant(Objects::Triggering, 4, 0, Keyword::Trample)).with_text("Whenever enchanted creature becomes blocked, it gets +4/+0 and gains trample until end of turn."))
}
