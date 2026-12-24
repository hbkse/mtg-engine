use crate::helpers::*;
use crate::ids::UMBILICUS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Umbilicus: At the beginning of each player's upkeep, that player may pay 2 life. If they don't, they return a permanent they control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(UMBILICUS, "Umbilicus", "{4}")
.with_ability(Ability::triggered(Trigger::step_begins(Step::Upkeep, Who::Any), vec![], Effect::PayOrElse { payer: PlayerRef::Triggering, cost: ResolutionCost::Life { amount: Amount::Fixed(2) }, then: None, otherwise: Some(Box::new(Effect::seq(vec![Effect::choose_objects(PlayerRef::Triggering, ObjectFilter::permanent().triggering_player_controls(), 1).named("chosen"), Effect::ReturnToHand(Objects::named("chosen"))]))) }).with_text("At the beginning of each player's upkeep, that player may pay 2 life. If they don't, they return a permanent they control to its owner's hand."))
}
