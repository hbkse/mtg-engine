use crate::helpers::*;
use crate::ids::DWARVEN_SHRINE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Dwarven Shrine: Whenever a player casts a spell, this enchantment deals X damage to that player, where X is twice the number of cards in all graveyards with the same name as that spell.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DWARVEN_SHRINE, "Dwarven Shrine", "{1}{R}{R}")
    .with_ability(Ability::triggered(Trigger::casts(Who::Any, ObjectFilter::spell()), vec![], Effect::DealDamage { from: Objects::This, to: DamageTo::Players(PlayerRef::Triggering), amount: Amount::Scaled(Box::new(same_named_in_graveyards()), 2) }).with_text("Whenever a player casts a spell, this enchantment deals X damage to that player, where X is twice the number of cards in all graveyards with the same name as that spell."))
}
