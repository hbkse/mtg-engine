use crate::helpers::*;
use crate::ids::ZOMBIE_CANNIBAL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Zombie Cannibal: Whenever this creature deals combat damage to a player, you may exile target card from that player's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZOMBIE_CANNIBAL, "Zombie Cannibal", "{B}", &["Zombie"], 1, 1)
    .with_ability(Ability::triggered(Trigger::this_deals_combat_damage_to_player(), vec![TargetSpec::object(ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::TriggeringPlayer))], may(Effect::exile(Objects::Target(0)))).with_text("Whenever this creature deals combat damage to a player, you may exile target card from that player's graveyard."))
}
