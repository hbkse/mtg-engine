use crate::helpers::*;
use crate::ids::REMEMBRANCE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Remembrance: Whenever a nontoken creature you control dies, you may search your library for a card with the same name as that creature, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(REMEMBRANCE, "Remembrance", "{3}{W}")
.with_ability(Ability::triggered(Trigger::dies(creatures_you_control().token(false)), vec![], Effect::Optional { effect: Box::new(Effect::search_library(ObjectFilter::card_in_library().with(Predicate::SameNameAs(Objects::Triggering)), 1, CardDestination::Hand)) }).with_text("Whenever a nontoken creature you control dies, you may search your library for a card with the same name as that creature, reveal it, put it into your hand, then shuffle."))
}
