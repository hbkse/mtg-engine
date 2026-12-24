use crate::ids::TOTAL_WAR;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, Predicate};

// Total War: Whenever a player attacks with one or more creatures, destroy all untapped non-Wall creatures that player controls that didn't attack, except for creatures the player hasn't controlled continuously since the beginning of the turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TOTAL_WAR,"Total War","{3}{R}")
.with_ability(
// Rule 508.1: only the active player attacks.
Ability::triggered(Trigger::attack(Who::Any, 1), vec![], Effect::Destroy(Objects::Matching(ObjectFilter::creature().tapped(false).not_subtype("Wall").controlled_by(ControllerFilter::ActivePlayer).controlled_since_turn_began(true).with(Predicate::Not(Box::new(Predicate::AttackedThisTurn)))))).with_text("Whenever a player attacks with one or more creatures, destroy all untapped non-Wall creatures that player controls that didn't attack, except for creatures the player hasn't controlled continuously since the beginning of the turn."))
}
