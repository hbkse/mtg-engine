use crate::helpers::*;
use crate::ids::IRON_MAIDEN;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};
use mtg_engine_core::turn::Step;

// Iron Maiden: At the beginning of each opponent's upkeep, this artifact deals X damage to that player, where X is the number of cards in their hand minus 4.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(IRON_MAIDEN, "Iron Maiden", "{3}")
.with_ability(Ability::triggered(Trigger::step_begins(Step::Upkeep, Who::Opponent), vec![], Effect::DealDamage { from: Objects::This, to: DamageTo::Players(PlayerRef::Triggering), amount: Amount::Plus(Box::new(count(ObjectFilter::card_in_hand().owned_by(ControllerFilter::TriggeringPlayer))), -4) }).with_text("At the beginning of each opponent's upkeep, this artifact deals X damage to that player, where X is the number of cards in their hand minus 4."))
}
