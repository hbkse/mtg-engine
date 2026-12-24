use crate::helpers::*;
use crate::ids::CEPHALID_SHRINE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Cephalid Shrine: Whenever a player casts a spell, counter that spell unless that player pays {X}, where X is the number of cards in all graveyards with the same name as the spell.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CEPHALID_SHRINE, "Cephalid Shrine", "{1}{U}{U}")
    .with_ability(Ability::triggered(Trigger::casts(Who::Any, ObjectFilter::spell()), vec![], unless_paid(PlayerRef::Triggering, ResolutionCost::ManaAmount { amount: same_named_in_graveyards() }, Effect::counter(Objects::Triggering))).with_text("Whenever a player casts a spell, counter that spell unless that player pays {X}, where X is the number of cards in all graveyards with the same name as the spell."))
}
