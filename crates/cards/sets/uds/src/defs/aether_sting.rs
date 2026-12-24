use crate::ids::AETHER_STING;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Aether Sting: Whenever an opponent casts a creature spell, this enchantment deals 1 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(AETHER_STING, "Aether Sting", "{3}{R}")
.with_ability(Ability::triggered(Trigger::casts(Who::Opponent, ObjectFilter::spell().with_type(CardType::Creature)), vec![], Effect::DealDamage { from: Objects::This, to: DamageTo::Players(PlayerRef::Triggering), amount: Amount::Fixed(1) }).with_text("Whenever an opponent casts a creature spell, this enchantment deals 1 damage to that player."))
}
