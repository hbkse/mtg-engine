use crate::helpers::*;
use crate::ids::BARBARIAN_BULLY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Barbarian Bully: Discard a card at random: This creature gets +2/+2 until end of turn unless a player has this creature deal 4 damage to them. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BARBARIAN_BULLY, "Barbarian Bully", "{2}{R}", &["Human", "Barbarian"], 2, 2)
    .with_ability(Ability::activated(vec![Cost::DiscardAtRandom], vec![], unless_any_player_damaged(4, Effect::pump_self(2, 2))).activate_only_once_each_turn().with_text("Discard a card at random: This creature gets +2/+2 until end of turn unless a player has this creature deal 4 damage to them. Activate only once each turn."))
}
