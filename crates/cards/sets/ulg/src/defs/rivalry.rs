use crate::helpers::*;
use crate::ids::RIVALRY;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::turn::Step;

// Rivalry: At the beginning of each player's upkeep, if that player controls more lands than each other player, this enchantment deals 2 damage to them.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RIVALRY, "Rivalry", "{2}{R}")
.with_ability(Ability::triggered_if(Trigger::step_begins(Step::Upkeep, Who::Any), active_player_controls_the_most_lands(), vec![], Effect::DealDamage { from: Objects::This, to: DamageTo::Players(PlayerRef::Triggering), amount: Amount::Fixed(2) }).with_text("At the beginning of each player's upkeep, if that player controls more lands than each other player, this enchantment deals 2 damage to them."))
}
