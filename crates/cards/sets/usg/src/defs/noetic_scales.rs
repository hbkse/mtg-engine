use crate::helpers::*;
use crate::ids::NOETIC_SCALES;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};
use mtg_engine_core::turn::Step;

// Noetic Scales: At the beginning of each player's upkeep, return to its owner's hand each creature that player controls with power greater than the number of cards in their hand.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(NOETIC_SCALES, "Noetic Scales", "{4}")
.with_ability(Ability::triggered(Trigger::step_begins(Step::Upkeep, Who::Any), vec![], Effect::ReturnToHand(Objects::Matching(ObjectFilter::creature().triggering_player_controls().min_power_amount(Amount::Plus(Box::new(count(ObjectFilter::card_in_hand().owned_by(ControllerFilter::TriggeringPlayer))), 1))))).with_text("At the beginning of each player's upkeep, return to its owner's hand each creature that player controls with power greater than the number of cards in their hand."))
}
