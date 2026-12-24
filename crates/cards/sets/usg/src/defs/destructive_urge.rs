use crate::helpers::*;
use crate::ids::DESTRUCTIVE_URGE;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Destructive Urge: Enchant creature
// Whenever enchanted creature deals combat damage to a player, that player sacrifices a land of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::aura(DESTRUCTIVE_URGE, "Destructive Urge", "{1}{R}{R}", ObjectFilter::creature())
.with_ability(Ability::triggered(Trigger::deals_damage(ObjectFilter::attached(), Some(true), DamageRecipient::Player(Who::Any)), vec![], Effect::PlayerSacrifices { player: PlayerRef::Triggering, filter: ObjectFilter::permanent().with_type(CardType::Land), count: Amount::Fixed(1) }).with_text("Whenever enchanted creature deals combat damage to a player, that player sacrifices a land of their choice."))
}
