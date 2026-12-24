use crate::helpers::*;
use crate::ids::WHEEL_OF_TORTURE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};
use mtg_engine_core::turn::Step;

// Wheel of Torture: At the beginning of each opponent's upkeep, this artifact deals X damage to that player, where X is 3 minus the number of cards in their hand.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WHEEL_OF_TORTURE, "Wheel of Torture", "{3}")
.with_ability(Ability::triggered(Trigger::step_begins(Step::Upkeep, Who::Opponent), vec![], Effect::DealDamage { from: Objects::This, to: DamageTo::Players(PlayerRef::Triggering), amount: Amount::Minus(Box::new(Amount::Fixed(3)), Box::new(count(ObjectFilter::card_in_hand().owned_by(ControllerFilter::TriggeringPlayer)))) }).with_text("At the beginning of each opponent's upkeep, this artifact deals X damage to that player, where X is 3 minus the number of cards in their hand."))
}
