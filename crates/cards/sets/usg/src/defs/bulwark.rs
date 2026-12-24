use crate::helpers::*;
use crate::ids::BULWARK;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bulwark: At the beginning of your upkeep, this enchantment deals X damage to target opponent, where X is the number of cards in your hand minus the number of cards in that player's hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BULWARK, "Bulwark", "{3}{R}{R}")
// Rule 107.1b: a negative difference deals no damage.
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![TargetSpec::opponent()], Effect::DealDamage { from: Objects::This, to: DamageTo::Target(0), amount: Amount::Minus(Box::new(count(ObjectFilter::card_in_hand().you_control())), Box::new(count(ObjectFilter::card_in_hand().controlled_by_target(0)))) }).with_text("At the beginning of your upkeep, this enchantment deals X damage to target opponent, where X is the number of cards in your hand minus the number of cards in that player's hand."))
}
